//! Hearing the accessibility bus (P15): which element took the focus, when the window it is in stopped being the one in
//! front, when a caret moved, and for the chips when a selection changed. It runs on a connection and a thread of its
//! own, so a slow app never holds up what is heard next.

use super::tree::{BUS, MATCH, Node, Tree};
use super::{Event, Table};
use crate::listen::{Hold, Told, next, start};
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
    /// An element may be written from now on, or no more.
    Turned(Node),
    /// A caret moved in an element.
    Caret(Node),
    /// The selection of an element changed; only the selection chips ask for it.
    Selected(Node),
}

/// Which events a listener asks for: the field watch's, or those and a selection's changes too.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Wants {
    /// The focus, a window left, a box turned editable or not, and a caret moved.
    Field,
    /// Those, and a selection changed.
    Selection,
}

/// The ears' thread; dropping it closes its connection, which ends the thread.
pub(crate) struct Ears(Arc<Hold>);

impl Ears {
    /// Starts hearing on a thread named `name` and tells `hear` each event `wants` names, waiting the table's time for
    /// the registry; `None` when no event could be asked for.
    pub(crate) fn start(
        name: &str,
        wait: Duration,
        wants: Wants,
        mut hear: impl FnMut(Heard) + Send + 'static,
    ) -> Option<Self> {
        let join = super::TABLE.as_ref()?.join();
        let work = move |hold: &Hold, told: &Told<()>| {
            let Some(tree) = Tree::join(wait) else {
                let _ = told.send(Err(()));
                return;
            };
            listen(&tree, wants, hold, told, &mut hear);
        };
        start(name, join, (), work).ok().map(Self)
    }
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// Asks for the table's events, says whether it could, then tells each until the owner closes the connection, blocking
/// only on the waits. One stream keeps them in order, as an app may say its window was left and at once its box has the
/// focus again.
fn listen(tree: &Tree, wants: Wants, hold: &Hold, told: &Told<()>, hear: &mut impl FnMut(Heard)) {
    let (t, conn) = (tree.t, &tree.conn);
    let mut all = MessageStream::from(conn);
    let field = [&t.focus, &t.left, &t.turned, &t.caret];
    let more = (wants == Wants::Selection).then_some(&t.selected);
    let mut events = field.into_iter().chain(more);
    let asked = |event| zbus::block_on(ask(t, conn, event)).is_some();
    if !events.all(asked) {
        let _ = told.send(Err(()));
        return;
    }
    if !hold.keep(conn) {
        let _ = zbus::block_on(conn.clone().close());
        return;
    }
    let _ = told.send(Ok(()));
    while let Some(msg) = zbus::block_on(next(&mut all)) {
        if let Some(heard) = heard(t, &msg) {
            hear(heard);
        }
    }
}

/// Asks the bus for the signal `event` comes as, and the registry for the event itself; `None` when either refused.
async fn ask(t: &Table, conn: &Connection, event: &Event) -> Option<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(event.interface.as_str())
        .member(event.member.as_str());
    let rule = match &event.detail {
        Some(detail) => rule.add_arg(detail.as_str()),
        None => rule,
    };
    let rule = (rule.build().ok()?.to_string(),);
    let (name, path) = BUS;
    conn.call_method(Some(name), path, Some(name), MATCH, &rule)
        .await
        .ok()?;
    let r = &t.registry;
    let (bus, interface) = (Some(r.bus.as_str()), Some(r.interface.as_str()));
    let ask = (event.ask.as_str(),);
    conn.call_method(bus, r.path.as_str(), interface, r.method.as_str(), &ask)
        .await
        .ok()
        .map(drop)
}

/// What `msg` tells; `None` for an element that lost the focus, which the next one or the window's end follows, or for
/// anything but the table's events.
fn heard(t: &Table, msg: &Message) -> Option<Heard> {
    let header = msg.header();
    if header.message_type() != Type::Signal {
        return None;
    }
    let app = header.sender()?.to_string();
    let member = header.member()?;
    if member.as_str() == t.left.member {
        return Some(Heard::Left(app));
    }
    let path = header.path()?.to_string();
    let node = Node { app, path };
    if member.as_str() == t.caret.member {
        return Some(Heard::Caret(node));
    }
    if member.as_str() == t.selected.member {
        return Some(Heard::Selected(node));
    }
    let body = msg.body();
    let told: Structure<'_> = body.deserialize().ok()?;
    // The state's name, then 1 when it turned on; the rest differs between toolkits.
    let [Variant::Str(state), Variant::I32(on), ..] = told.fields() else {
        return None;
    };
    if t.turned.detail.as_deref() == Some(state.as_str()) {
        return Some(Heard::Turned(node));
    }
    (*on == 1).then_some(Heard::Focus(node))
}
