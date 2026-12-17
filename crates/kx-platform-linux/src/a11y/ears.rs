//! Hearing the accessibility bus (P15): which element took the focus, and when the window it is in stopped being the one
//! in front. It runs on a connection and a thread of its own, so a slow app never holds up what is heard next.

use super::tree::{Node, Tree};
use super::{Event, Table};
use crate::listen::{Hold, Told, either, start};
use std::sync::Arc;
use std::time::Duration;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, MessageStream, Structure, Variant};

/// What was heard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Heard {
    /// An element took the focus.
    Focus(Node),
    /// The app with this name on the bus has no window in front any more.
    Left(String),
}

/// The ears' thread; dropping it closes its connection, which ends the thread.
pub(crate) struct Ears(Arc<Hold>);

impl Ears {
    /// Starts hearing on a thread named `name` and tells `hear` each event, waiting the table's time for the registry;
    /// `None` when no event could be asked for.
    pub(crate) fn start(
        name: &str,
        wait: Duration,
        mut hear: impl FnMut(Heard) + Send + 'static,
    ) -> Option<Self> {
        let join = super::TABLE.as_ref()?.join();
        let work = move |hold: &Hold, told: &Told<()>| {
            let Some(tree) = Tree::join(wait) else {
                let _ = told.send(Err(()));
                return;
            };
            listen(&tree, hold, told, &mut hear);
        };
        start(name, join, (), work).ok().map(Self)
    }
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// Asks for the table's events, says whether it could, then tells each until the owner closes the connection. Only the
/// waits are blocked on, as `hear` asks the bus itself.
fn listen(tree: &Tree, hold: &Hold, told: &Told<()>, hear: &mut impl FnMut(Heard)) {
    let (t, conn) = (tree.t, &tree.conn);
    let ask = |event| zbus::block_on(asked(t, conn, event));
    let (Some(mut focus), Some(mut left)) = (ask(&t.focus), ask(&t.left)) else {
        let _ = told.send(Err(()));
        return;
    };
    if !hold.keep(conn) {
        let _ = zbus::block_on(conn.clone().close());
        return;
    }
    let _ = told.send(Ok(()));
    while let Some(msg) = zbus::block_on(either(&mut focus, &mut left)) {
        if let Some(heard) = heard(t, &msg) {
            hear(heard);
        }
    }
}

/// Asks the registry for `event`, and hears the signal it comes as.
async fn asked(t: &Table, conn: &Connection, event: &Event) -> Option<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(event.interface.as_str())
        .member(event.member.as_str());
    let rule = match &event.detail {
        Some(detail) => rule.add_arg(detail.as_str()),
        None => rule,
    };
    let stream = MessageStream::for_match_rule(rule.build().ok()?, conn, None);
    let stream = stream.await.ok()?;
    let r = &t.registry;
    let (bus, interface) = (Some(r.bus.as_str()), Some(r.interface.as_str()));
    let ask = (event.ask.as_str(),);
    conn.call_method(bus, r.path.as_str(), interface, r.method.as_str(), &ask)
        .await
        .ok()?;
    Some(stream)
}

/// What `msg` tells; `None` for an element that lost the focus, which the next one or the window's end follows.
fn heard(t: &Table, msg: &Message) -> Option<Heard> {
    let header = msg.header();
    let app = header.sender()?.to_string();
    if header.member()?.as_str() == t.left.member {
        return Some(Heard::Left(app));
    }
    let body = msg.body();
    let told: Structure<'_> = body.deserialize().ok()?;
    // Its second value is 1 for the state turned on; the rest differs between toolkits.
    let on = matches!(told.fields().get(1), Some(Variant::I32(1)));
    let path = header.path()?.to_string();
    on.then_some(Heard::Focus(Node { app, path }))
}
