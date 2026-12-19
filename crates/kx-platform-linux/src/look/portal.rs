//! The portal side of the look: `read` asks `ReadAll` on a thread of its own (`kx-look-read`), and the watch thread
//! (`kx-look`) follows `SettingChanged` on a connection of its own, reads every key, and tells each new look once.
//! Every wait is the table's.

use super::{Prefs, Said, TABLE, Table, language};
use crate::bus::Bus;
use crate::listen::{Hold, Told, next, start, within};
use crate::x11::lock;
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::{SysLook, SystemLook, UiError, WatchGuard};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};
use zbus::connection::Builder;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream, OwnedVariant, Variant};

/// The watch thread's name.
const THREAD: &str = "kx-look";
/// The name of `read`'s thread.
const READ: &str = "kx-look-read";

/// Where a watch tells each new look.
type OnLook = Box<dyn Fn(SysLook) + Send>;

/// The system look on Linux: the XDG settings portal's appearance, and the display language from the locale.
#[derive(Default)]
pub struct LinuxLook {
    bus: Arc<Bus>,
    /// The look `read` gave last; the watch tells a look only once it differs.
    last: Mutex<Option<SysLook>>,
}

impl SystemLook for LinuxLook {
    /// The look the portal gives now, asked off the caller's thread, as a `tcp:` bus could hang; the default look
    /// without a table, a portal or an answer within the table's wait.
    fn read(&self) -> SysLook {
        let Some(t) = TABLE.as_ref() else {
            return SysLook::default();
        };
        let bus = Arc::clone(&self.bus);
        let asked = within(READ, t.wait(), move || {
            let conn = bus.get(t.wait())?;
            zbus::block_on(read_all(&conn, t))
        });
        let look = asked.flatten().map_or_else(SysLook::default, |p| p.look(t));
        *lock(&self.last) = Some(look);
        look
    }

    /// Starts the watch thread and waits the table's time at most for it to join the bus; the guard closes its
    /// connection, which ends the thread.
    fn watch(&self, on_change: OnLook) -> Result<WatchGuard, UiError> {
        let t = TABLE.as_ref().ok_or(UiError::Refused(NOT_BUILT))?;
        let last = *lock(&self.last);
        let work = move |hold: &Hold, told: &Told<UiError>| {
            zbus::block_on(follow(t, hold, told, last, on_change));
        };
        let hold = start(THREAD, t.wait(), UiError::Refused(t.codes.lost), work)?;
        Ok(WatchGuard::new(move || hold.close()))
    }

    fn ui_language(&self) -> String {
        TABLE
            .as_ref()
            .map(|t| language(t, |name| std::env::var_os(name)))
            .unwrap_or_default()
    }
}

/// The appearance keys the portal holds now; `None` when it will not say.
async fn read_all(conn: &Connection, t: &Table) -> Option<Prefs> {
    let p = &t.portal;
    let spaces = (vec![p.namespace.as_str()],);
    let ask = conn.call_method(
        Some(p.bus.as_str()),
        p.path.as_str(),
        Some(p.interface.as_str()),
        p.read_all.as_str(),
        &spaces,
    );
    let reply = ask.await.ok()?;
    let body = reply.body();
    let all: HashMap<String, HashMap<String, OwnedVariant>> = body.deserialize().ok()?;
    let mut prefs = Prefs::default();
    for (key, value) in all.get(&p.namespace)? {
        prefs.hear(t, key, said(value));
    }
    Some(prefs)
}

/// Joins the bus and asks for the portal's changes, says whether it could, then reads every key and tells each new
/// look until the owner closes the connection.
async fn follow(t: &Table, hold: &Hold, told: &Told<UiError>, last: Option<SysLook>, on: OnLook) {
    let Some((conn, mut stream)) = joined(t).await else {
        let _ = told.send(Err(UiError::Refused(t.codes.lost)));
        return;
    };
    if !hold.keep(&conn) {
        let _ = conn.close().await;
        return;
    }
    // An owner that gave up already closed the connection, so the stream below ends at once.
    let _ = told.send(Ok(()));
    let prefs = read_all(&conn, t).await;
    let mut watch = Watch { t, prefs, last, on };
    watch.tell();
    while let Some(msg) = next(&mut stream).await {
        watch.hear(&conn, &msg).await;
    }
}

/// The watch's own connection and its stream of the portal's appearance changes; `None` without a session bus.
async fn joined(t: &Table) -> Option<(Connection, MessageStream)> {
    let p = &t.portal;
    let conn = Builder::session()
        .method_timeout(t.wait())
        .build()
        .await
        .ok()?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(p.bus.as_str())
        .path(p.path.as_str())
        .interface(p.interface.as_str())
        .member(p.changed.as_str())
        .add_arg(p.namespace.as_str())
        .build()
        .ok()?;
    let stream = MessageStream::for_match_rule(rule, &conn, None)
        .await
        .ok()?;
    Some((conn, stream))
}

/// What the watch knows: every key once a `ReadAll` answered (`None` before), and the look told last.
struct Watch<'t> {
    t: &'t Table,
    prefs: Option<Prefs>,
    last: Option<SysLook>,
    on: OnLook,
}

impl Watch<'_> {
    /// Takes one change; before any `ReadAll` answered it reads every key again instead, so a look is never told from
    /// one key alone, and a dark desktop is never told light.
    async fn hear(&mut self, conn: &Connection, msg: &Message) {
        let body = msg.body();
        let Ok((space, key, value)) = body.deserialize::<(String, String, OwnedVariant)>() else {
            return;
        };
        if space != self.t.portal.namespace {
            return;
        }
        match &mut self.prefs {
            Some(prefs) => {
                prefs.hear(self.t, &key, said(&value));
            }
            None => self.prefs = read_all(conn, self.t).await,
        }
        self.tell();
    }

    /// Tells the look when it is known and differs from the last one told; a panic in `on` must not end the watch.
    fn tell(&mut self) {
        let Some(now) = self.prefs.map(|p| p.look(self.t)) else {
            return;
        };
        if self.last != Some(now) {
            self.last = Some(now);
            let on = &self.on;
            let _ = catch_unwind(AssertUnwindSafe(|| on(now)));
        }
    }
}

/// What a portal value is, for `Prefs`; a value wrapped in another variant reads as the inner one.
fn said(value: &Variant<'_>) -> Said {
    match value {
        Variant::U32(n) => Said::Number(*n),
        Variant::Structure(s) => match s.fields() {
            [Variant::F64(r), Variant::F64(g), Variant::F64(b)] => Said::Colour([*r, *g, *b]),
            _ => Said::Other,
        },
        Variant::Variant(inner) => said(inner),
        _ => Said::Other,
    }
}

#[cfg(test)]
mod tests;
