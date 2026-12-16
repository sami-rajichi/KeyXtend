//! The desktop's side of the layouts (P15): GNOME's input sources and their order through the XDG settings portal, KDE's
//! kxkbrc, and `KWin`'s layout in front and pick over D-Bus. An answer is asked again off the caller's thread after the
//! first one, and each call waits the table's time.

use super::Table;
use super::fresh::{Fresh, thread};
use super::ports::Desk;
use crate::bus::Bus;
use serde::Serialize;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;
use zbus::zvariant::DynamicType;
use zbus::{Connection, Message, OwnedVariant};

/// GNOME's input sources as the portal said them, each a type and an id; `None` when it would not say.
type Sources = Option<Vec<(String, String)>>;

/// The desktop's calls, over the session bus joined at the first one.
pub(crate) struct BusDesk {
    bus: Arc<Bus>,
    sources: Fresh<Sources>,
    mru: Fresh<Sources>,
    front: Fresh<Option<u32>>,
}

impl Default for BusDesk {
    fn default() -> Self {
        Self {
            bus: Arc::default(),
            sources: Fresh::new(thread),
            mru: Fresh::new(thread),
            front: Fresh::new(thread),
        }
    }
}

impl Desk for BusDesk {
    /// The portal's last answer; only the first call waits for it.
    fn gnome_sources(&self, t: &'static Table) -> Sources {
        let bus = Arc::clone(&self.bus);
        self.sources.get(move || sources(&bus, t, &t.gnome.key))
    }

    /// The portal's last answer; only the first call waits for it.
    fn gnome_mru(&self, t: &'static Table) -> Sources {
        let bus = Arc::clone(&self.bus);
        self.mru.get(move || sources(&bus, t, &t.gnome.mru))
    }

    fn kxkbrc(&self, t: &'static Table) -> Option<String> {
        kxkbrc(t)
    }

    /// `KWin`'s last answer, or our last pick; only the first call waits for it.
    fn kde_front(&self, t: &'static Table) -> Option<u32> {
        let bus = Arc::clone(&self.bus);
        let ask = move || kwin(&bus, t, &t.kde.get, &())?.body().deserialize().ok();
        self.front.get(ask)
    }

    fn kde_pick(&self, t: &'static Table, index: u32) -> Option<bool> {
        let reply = kwin(&self.bus, t, &t.kde.set, &(index,))?;
        let picked: bool = reply.body().deserialize().ok()?;
        if picked {
            self.front.set(Some(index));
        }
        Some(picked)
    }
}

/// The session bus, its calls waiting at most the table's time; `None` without one.
fn joined(bus: &Bus, table: &Table) -> Option<Connection> {
    bus.get(Duration::from_millis(table.limits.timeout_ms))
}

/// `KWin`'s answer to `method` of its layouts with `args`; `None` when it could not be asked.
fn kwin(
    bus: &Bus,
    table: &Table,
    method: &str,
    args: &(impl Serialize + DynamicType),
) -> Option<Message> {
    let k = &table.kde;
    let bus = joined(bus, table)?;
    let ask = bus.call_method(
        Some(k.bus.as_str()),
        k.path.as_str(),
        Some(k.interface.as_str()),
        method,
        args,
    );
    zbus::block_on(ask).ok()
}

/// A list of GNOME's input sources, its schema's `key`, through the settings portal.
fn sources(bus: &Bus, table: &Table, key: &str) -> Sources {
    let g = &table.gnome;
    let bus = joined(bus, table)?;
    let args = (g.schema.as_str(), key);
    let ask = bus.call_method(
        Some(g.bus.as_str()),
        g.path.as_str(),
        Some(g.interface.as_str()),
        g.read.as_str(),
        &args,
    );
    let reply = zbus::block_on(ask).ok()?;
    let value: OwnedVariant = reply.body().deserialize().ok()?;
    Vec::try_from(value).ok()
}

/// KDE's kxkbrc text, from the user's config folder; `None` when it cannot be read within the table's size.
fn kxkbrc(table: &Table) -> Option<String> {
    let path = table
        .config_dir(|name| std::env::var_os(name))?
        .join(&table.kde.file);
    let file = std::fs::File::open(path).ok()?;
    let mut text = String::new();
    file.take(table.limits.max_bytes)
        .read_to_string(&mut text)
        .ok()?;
    Some(text)
}
