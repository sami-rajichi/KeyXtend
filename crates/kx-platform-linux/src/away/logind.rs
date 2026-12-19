//! The logind side of the away watch: a thread of its own (`kx-away`) joins the system bus, finds this session's real
//! path through logind's alias, and tells each change of that session's lock flag and each sleep signal. Every wait is
//! the table's.

use super::{TABLE, Table, lock_note, sleep_note};
use crate::listen::{Hold, Told, either, start};
use kx_module_api::ports::{SessionError, SessionNote, SessionRun, SessionWatch};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use zbus::connection::Builder;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream, OwnedObjectPath, OwnedVariant, Variant};

/// The watch thread's name.
const THREAD: &str = "kx-away";

/// Where the watch tells each note.
type Tell = Box<dyn Fn(SessionNote) + Send>;

/// The bus logind answers on: the system's, or in the live tests the test's own session bus.
#[derive(Clone, Copy, Debug, Default)]
pub(super) enum Line {
    /// The system bus, where logind runs.
    #[default]
    System,
    /// The test's own session bus, where a stand-in logind runs.
    #[cfg(test)]
    Test,
}

/// The away watch on Linux: logind's lock flag for this session and its sleep signal.
#[derive(Debug, Default)]
pub struct LinuxAway {
    line: Line,
}

impl LinuxAway {
    /// A watch that asks logind on `line`.
    #[cfg(test)]
    pub(super) fn on(line: Line) -> Self {
        Self { line }
    }
}

impl SessionWatch for LinuxAway {
    /// Starts the watch thread and waits the table's time at most for it to follow logind; dropping the run closes its
    /// connection, which ends the thread.
    fn watch(&self, tell: Tell) -> Result<Box<dyn SessionRun>, SessionError> {
        let t = TABLE.as_ref().ok_or(SessionError::Unavailable)?;
        let line = self.line;
        let work = move |hold: &Hold, told: &Told<SessionError>| {
            zbus::block_on(follow(t, line, hold, told, tell));
        };
        let hold = start(THREAD, t.wait(), SessionError::Unavailable, work)?;
        Ok(Box::new(Run(hold)))
    }
}

/// A running watch; dropping it closes the watch's connection.
struct Run(Arc<Hold>);

impl SessionRun for Run {}

impl Drop for Run {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// Joins the bus and follows logind, says whether it could, then tells each note until the owner closes the connection.
async fn follow(t: &Table, line: Line, hold: &Hold, told: &Told<SessionError>, tell: Tell) {
    let Some((conn, path)) = joined(t, line).await else {
        let _ = told.send(Err(SessionError::Unavailable));
        return;
    };
    let Some((mut locks, mut sleeps)) = streams(t, &conn, &path).await else {
        let _ = told.send(Err(SessionError::Unavailable));
        return;
    };
    if !hold.keep(&conn) {
        let _ = conn.close().await;
        return;
    }
    // An owner that gave up already closed the connection, so the streams below end at once.
    let _ = told.send(Ok(()));
    while let Some(msg) = either(&mut locks, &mut sleeps).await {
        if let Some(note) = heard(t, &msg) {
            let _ = catch_unwind(AssertUnwindSafe(|| tell(note)));
        }
    }
    if hold.conn().is_some() {
        tracing::warn!("the system bus closed, so a lock is no longer seen");
    }
}

/// The watch's own connection and this session's real path; `None` without logind or a session.
async fn joined(t: &Table, line: Line) -> Option<(Connection, OwnedObjectPath)> {
    let builder = match line {
        Line::System => Builder::system(),
        #[cfg(test)]
        Line::Test => Builder::session(),
    };
    let conn = builder.method_timeout(t.wait()).build().await.ok()?;
    let (l, p) = (&t.logind, &t.properties);
    let asked = (l.session.as_str(), p.id.as_str());
    let reply = conn
        .call_method(
            Some(l.bus.as_str()),
            l.own.as_str(),
            Some(p.interface.as_str()),
            p.get.as_str(),
            &asked,
        )
        .await
        .ok()?;
    let id: String = reply
        .body()
        .deserialize::<OwnedVariant>()
        .ok()?
        .try_into()
        .ok()?;
    let reply = conn
        .call_method(
            Some(l.bus.as_str()),
            l.manager.as_str(),
            Some(l.manager_interface.as_str()),
            l.get_session.as_str(),
            &(id,),
        )
        .await
        .ok()?;
    let path = reply.body().deserialize().ok()?;
    Some((conn, path))
}

/// The streams of this session's property changes and of the sleep signal; `None` when logind's names do not build.
async fn streams(
    t: &Table,
    conn: &Connection,
    path: &OwnedObjectPath,
) -> Option<(MessageStream, MessageStream)> {
    let (l, p) = (&t.logind, &t.properties);
    let locks = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(l.bus.as_str())
        .path(path.as_str())
        .interface(p.interface.as_str())
        .member(p.changed.as_str())
        .add_arg(l.session.as_str())
        .build()
        .ok()?;
    let sleeps = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(l.bus.as_str())
        .path(l.manager.as_str())
        .interface(l.manager_interface.as_str())
        .member(l.sleep.as_str())
        .build()
        .ok()?;
    let locks = MessageStream::for_match_rule(locks, conn, None)
        .await
        .ok()?;
    let sleeps = MessageStream::for_match_rule(sleeps, conn, None)
        .await
        .ok()?;
    Some((locks, sleeps))
}

/// The note `msg` gives: a lock flag in a session's changed properties, or a sleep signal; none for anything else.
fn heard(t: &Table, msg: &Message) -> Option<SessionNote> {
    let header = msg.header();
    let member = header.member()?;
    let body = msg.body();
    if member.as_str() == t.logind.sleep {
        return body
            .deserialize::<(bool,)>()
            .ok()
            .map(|(start,)| sleep_note(start));
    }
    let (_, changed, _): (String, HashMap<String, OwnedVariant>, Vec<String>) =
        body.deserialize().ok()?;
    match &**changed.get(&t.properties.locked)? {
        Variant::Bool(locked) => Some(lock_note(*locked)),
        _ => None,
    }
}
