//! A stand-in service on the test's own session bus, for the live bus tests. They share one bus and its well-known
//! names, so run them one at a time, as CI does: `dbus-run-session -- cargo test -p kx-platform-linux --lib --
//! --ignored --test-threads=1 listen:: tray:: look:: open:: power:: field:: selection:: away::`.
#![cfg(target_os = "linux")]

use crate::listen::next;
use std::thread;
use zbus::connection::Builder;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream};

/// A stand-in service; dropping it closes its connection, so its name is free for the next test.
pub(crate) struct Fake(pub Connection);

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = zbus::block_on(self.0.clone().close());
    }
}

/// Takes `name` on the session bus and answers each method call to it with `answer`, on a thread of its own; the
/// fake's connection emits its signals.
pub(crate) fn serve(
    name: &str,
    mut answer: impl FnMut(&Connection, &Message) + Send + 'static,
) -> Fake {
    let (conn, mut calls) = zbus::block_on(async {
        let conn = Builder::session().build().await.expect("a session bus");
        let rule = MatchRule::builder()
            .msg_type(Type::MethodCall)
            .build()
            .expect("a rule");
        // The stream comes first, so no call sent once the name is taken is missed.
        let calls = MessageStream::for_match_rule(rule, &conn, None)
            .await
            .expect("a stream");
        conn.request_name(name).await.expect("the fake's name");
        (conn, calls)
    });
    let serving = conn.clone();
    thread::spawn(move || {
        while let Some(call) = zbus::block_on(next(&mut calls)) {
            answer(&serving, &call);
        }
    });
    Fake(conn)
}

/// Replies `body` to `call`.
pub(crate) fn reply<B>(conn: &Connection, call: &Message, body: &B)
where
    B: serde::Serialize + zbus::DynamicType,
{
    zbus::block_on(conn.reply(&call.header(), body)).expect("a reply");
}

/// The member a call names.
pub(crate) fn member(call: &Message) -> String {
    call.header()
        .member()
        .map(ToString::to_string)
        .unwrap_or_default()
}
