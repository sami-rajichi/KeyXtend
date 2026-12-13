//! The desktop's side of the layouts (P15): GNOME's input sources and their order through the XDG settings portal,
//! each asked again off the caller's thread after the first answer, KDE's kxkbrc, and KDE's pick over D-Bus. Each call
//! waits the table's time.

use super::Table;
use super::fresh::{Fresh, thread};
use super::ports::Desk;
use crate::bus::Bus;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;
use zbus::{Connection, OwnedVariant};

/// GNOME's input sources as the portal said them, each a type and an id; `None` when it would not say.
type Sources = Option<Vec<(String, String)>>;

/// The desktop's calls, over the session bus joined at the first one.
pub(crate) struct BusDesk {
    bus: Arc<Bus>,
    sources: Fresh<Sources>,
    mru: Fresh<Sources>,
}

impl Default for BusDesk {
    fn default() -> Self {
        Self {
            bus: Arc::default(),
            sources: Fresh::new(thread),
            mru: Fresh::new(thread),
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

    fn kde_pick(&self, t: &'static Table, index: u32) -> Option<bool> {
        let k = &t.kde;
        let bus = joined(&self.bus, t)?;
        let args = (index,);
        let ask = bus.call_method(
            Some(k.bus.as_str()),
            k.path.as_str(),
            Some(k.interface.as_str()),
            k.set.as_str(),
            &args,
        );
        let reply = zbus::block_on(ask).ok()?;
        reply.body().deserialize::<bool>().ok()
    }
}

/// The session bus, its calls waiting at most the table's time; `None` without one.
fn joined(bus: &Bus, table: &Table) -> Option<Connection> {
    bus.get(Duration::from_millis(table.limits.timeout_ms))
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
