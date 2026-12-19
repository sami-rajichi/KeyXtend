//! The item's thread: joins the bus, finds a watcher and registers with it (again whenever a watcher starts), answers
//! the hosts' calls and tells each click, until the owner closes its connection.

use super::{Heard, Pixmap, Shown, Table, Value, heard, intro, props};
use crate::listen::{Hold, Told, either};
use crate::x11::lock;
use kx_module_api::ports::Point;
use kx_platform::ui::{OnTray, TrayEvent, UiError};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use zbus::connection::Builder;
use zbus::message::{Flags, Type};
use zbus::names::InterfaceName;
use zbus::{Connection, MatchRule, Message, MessageStream, ObjectPath, Variant};

/// The item's calls and the watcher's restarts, as one connection hears them.
type Joined = (Connection, MessageStream, MessageStream);

/// Runs the item until the owner closes its connection; `told` hears first whether a watcher took it.
pub(super) async fn run(
    t: &Table,
    hold: &Hold,
    shown: &Mutex<Shown>,
    told: &Told<UiError>,
    on: OnTray,
) {
    let Some((conn, mut calls, mut owners)) = start(t, hold, told).await else {
        return;
    };
    while let Some(msg) = either(&mut calls, &mut owners).await {
        match msg.message_type() {
            Type::MethodCall => answer(t, &conn, &msg, shown, &on).await,
            // A watcher that does not take the item again leaves it off the panel until the next one starts.
            Type::Signal if restarted(t, &msg) => {
                let _ = register(t, &conn).await;
            }
            _ => {}
        }
    }
}

/// Joins the bus, keeps the connection for the owner and registers with the watcher if one runs; `None`, once `told`,
/// when any step failed or the owner let go.
async fn start(t: &Table, hold: &Hold, told: &Told<UiError>) -> Option<Joined> {
    let lost = UiError::Refused(t.codes.lost);
    let Some((conn, calls, owners)) = joined(t).await else {
        let _ = told.send(Err(lost));
        return None;
    };
    if !hold.keep(&conn) {
        let _ = conn.close().await;
        return None;
    }
    let found = match watched(t, &conn).await {
        Some(true) => register(t, &conn).await.map_err(|_| lost),
        // No watcher yet: `owners` hears when one starts, and the item registers then.
        Some(false) => Ok(()),
        None => Err(lost),
    };
    let ok = found.is_ok();
    // On a failure or a late answer the owner closes the connection.
    (told.send(found).is_ok() && ok).then_some((conn, calls, owners))
}

/// The item's own connection, every method call to it, and the bus's word that a watcher's owner changed.
async fn joined(t: &Table) -> Option<Joined> {
    let b = &t.bus;
    let conn = Builder::session()
        .method_timeout(t.wait())
        .build()
        .await
        .ok()?;
    let calls = MatchRule::builder()
        .msg_type(Type::MethodCall)
        .build()
        .ok()?;
    let owners = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(b.name.as_str())
        .path(b.path.as_str())
        .interface(b.interface.as_str())
        .member(b.owner_changed.as_str())
        .add_arg(t.watcher.bus.as_str())
        .build()
        .ok()?;
    let calls = MessageStream::for_match_rule(calls, &conn, None)
        .await
        .ok()?;
    let owners = MessageStream::for_match_rule(owners, &conn, None)
        .await
        .ok()?;
    Some((conn, calls, owners))
}

/// Whether a watcher runs; `None` when the bus will not say.
async fn watched(t: &Table, conn: &Connection) -> Option<bool> {
    let (b, name) = (&t.bus, (t.watcher.bus.as_str(),));
    let ask = conn.call_method(
        Some(b.name.as_str()),
        b.path.as_str(),
        Some(b.interface.as_str()),
        b.has_owner.as_str(),
        &name,
    );
    let reply = ask.await.ok()?;
    let body = reply.body();
    body.deserialize::<bool>().ok()
}

/// Gives the watcher the item's path, asking no answer; the watcher pairs it with this connection's name.
async fn register(t: &Table, conn: &Connection) -> zbus::Result<()> {
    let w = &t.watcher;
    let ask = Message::method_call(w.path.as_str(), w.register.as_str())
        .destination(w.bus.as_str())
        .interface(w.interface.as_str())
        .with_flags(Flags::NO_REPLY_EXPECTED)
        .build(&(t.item.path.as_str(),))?;
    conn.send(&ask).await
}

/// True when `signal` says a watcher started.
fn restarted(t: &Table, signal: &Message) -> bool {
    let body = signal.body();
    let said = body.deserialize::<(String, String, String)>();
    said.is_ok_and(|(name, _, owner)| t.rewatched(&name, &owner))
}

/// Tells the hosts to read the picture, the tooltip and the title again.
pub(super) async fn changed(t: &Table, conn: &Connection) -> zbus::Result<()> {
    let i = &t.item;
    for signal in [&i.new_icon, &i.new_tip, &i.new_title] {
        let (path, interface) = (i.path.as_str(), i.interface.as_str());
        conn.emit_signal(None::<&str>, path, interface, signal.as_str(), &())
            .await?;
    }
    Ok(())
}

/// Answers one call; a click is answered first, then told.
async fn answer(t: &Table, conn: &Connection, call: &Message, shown: &Mutex<Shown>, on: &OnTray) {
    let hdr = call.header();
    let (Some(path), Some(member)) = (hdr.path(), hdr.member()) else {
        return;
    };
    let interface = hdr.interface().map(InterfaceName::as_str);
    let asked = heard(t, path.as_str(), interface, member.as_str());
    // A reply that cannot be sent finds the connection closing, which ends the thread.
    let _ = match asked {
        Heard::Click | Heard::Quiet | Heard::Ping => conn.reply(&hdr, &()).await,
        Heard::Get => get(t, conn, call, now(t, shown)).await,
        Heard::GetAll => conn.reply(&hdr, &all(t, call, now(t, shown))).await,
        Heard::Introspect => conn.reply(&hdr, &intro(t, &typed(now(t, shown)))).await,
        Heard::Unknown => {
            let error = t.std.unknown_method.as_str();
            conn.reply_error(&hdr, error, &()).await
        }
    };
    if asked == Heard::Click {
        tell(call, on);
    }
}

/// The item's properties now; the lock is let go before any reply is sent.
fn now<'t>(t: &'t Table, shown: &Mutex<Shown>) -> Vec<(&'t str, Value)> {
    let now = lock(shown).clone();
    props(t, &now)
}

/// Answers `Get(s interface, s name)` with the property's value, or `unknown_property`.
async fn get(
    t: &Table,
    conn: &Connection,
    call: &Message,
    props: Vec<(&str, Value)>,
) -> zbus::Result<()> {
    let body = call.body();
    let asked = body.deserialize::<(String, String)>().ok();
    let ours = asked.filter(|(interface, _)| *interface == t.item.interface);
    let value = ours
        .and_then(|(_, name)| props.into_iter().find(|(n, _)| *n == name))
        .and_then(|(_, value)| variant(value));
    if let Some(value) = value {
        conn.reply(&call.header(), &value).await
    } else {
        let error = t.std.unknown_property.as_str();
        conn.reply_error(&call.header(), error, &()).await
    }
}

/// The answer to `GetAll(s interface)`: every property for the item's interface, none for another.
fn all<'t>(
    t: &Table,
    call: &Message,
    props: Vec<(&'t str, Value)>,
) -> HashMap<&'t str, Variant<'static>> {
    let body = call.body();
    let asked = body.deserialize::<(String,)>();
    if !asked.is_ok_and(|(interface,)| interface == t.item.interface) {
        return HashMap::new();
    }
    props
        .into_iter()
        .filter_map(|(name, value)| Some((name, variant(value)?)))
        .collect()
}

/// `value` as the bus carries it; `None` for a path the bus would refuse.
fn variant(value: Value) -> Option<Variant<'static>> {
    Some(match value {
        Value::Text(text) => Variant::from(text),
        Value::Path(path) => Variant::from(ObjectPath::try_from(path).ok()?),
        Value::Flag(flag) => Variant::from(flag),
        Value::Pixmaps(list) => Variant::from(pixmaps(list)),
        Value::Tip(title) => {
            Variant::from((String::new(), pixmaps(Vec::new()), title, String::new()))
        }
    })
}

/// Each property's name and its value's signature, read from the value as the bus carries it.
fn typed(props: Vec<(&str, Value)>) -> Vec<(&str, String)> {
    let signed = |(name, value)| Some((name, variant(value)?.value_signature().to_string()));
    props.into_iter().filter_map(signed).collect()
}

/// Pictures as `a(iiay)`.
fn pixmaps(list: Vec<Pixmap>) -> Vec<(i32, i32, Vec<u8>)> {
    list.into_iter()
        .map(|p| (p.width, p.height, p.argb))
        .collect()
}

/// Tells a click at the point `call` gives; a panic must not end the item.
fn tell(call: &Message, on: &OnTray) {
    let body = call.body();
    let Ok((x, y)) = body.deserialize::<(i32, i32)>() else {
        return;
    };
    let _ = catch_unwind(AssertUnwindSafe(|| on(TrayEvent::Click(Point { x, y }))));
}

#[cfg(test)]
mod tests;
