//! The shortcuts the desktop does without keys, over D-Bus: the file manager shows the home folder, the user's systemd
//! starts the system monitor, and KDE runs its Emoji Selector's shortcut. We start no process, and the program gets
//! the session's environment, not ours.

use super::{Call, Files, Invoke, Monitor, Table};
use crate::bus::Bus;
use crate::uri;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use zbus::Variant;

/// Where a unit name of the table takes its number.
const SLOT: &str = "{}";

/// One property of the unit systemd is asked to start.
type Property<'a> = (&'a str, Variant<'a>);

/// The desktop's calls, on one session-bus connection.
#[derive(Default)]
pub(super) struct Calls(Bus);

impl Calls {
    /// Has the desktop do `call`; `None` when it would not.
    pub(super) fn run(&self, t: &Table, call: Call) -> Option<()> {
        let bus = self.0.get(Duration::from_millis(t.bus_timeout_ms))?;
        match call {
            Call::Files => files(&bus, &t.files),
            Call::Monitor => start(&bus, &t.monitor, program(&t.monitor)?),
            Call::Emoji => invoke(&bus, &t.emoji),
        }
    }
}

/// True when `call` can be done here: a system monitor needs its program.
pub(super) fn able(t: &Table, call: Call) -> bool {
    match call {
        Call::Files | Call::Emoji => true,
        Call::Monitor => program(&t.monitor).is_some(),
    }
}

/// The first installed system monitor.
fn program(m: &Monitor) -> Option<&Path> {
    let mut all = m.programs.iter().map(PathBuf::as_path);
    all.find(|p| p.is_file())
}

/// Asks the file manager to show the home folder; it answers nothing, so a slow start never blocks the keyboard.
fn files(bus: &zbus::Connection, f: &Files) -> Option<()> {
    let home = std::env::var_os(&f.home)?;
    let uri = uri::of_path(home.as_encoded_bytes())?;
    f.ask.tell(bus, &(vec![uri], ""))
}

/// Has the desktop run shortcut action `i`; it answers nothing, so a slow start never blocks the keyboard.
fn invoke(bus: &zbus::Connection, i: &Invoke) -> Option<()> {
    i.ask.tell(bus, &(i.shortcut.as_str(),))
}

/// Has systemd start `program` with no arguments, as a unit of its own that is forgotten once it ends.
fn start(bus: &zbus::Connection, m: &Monitor, program: &Path) -> Option<()> {
    let program = program.to_str()?;
    let exec = vec![(program, vec![program], false)];
    let properties: Vec<Property<'_>> = vec![
        (&m.exec, Variant::new(exec)),
        (&m.collect, Variant::new(m.collected.as_str())),
    ];
    let none: Vec<(&str, Vec<Property<'_>>)> = Vec::new();
    let body = (unit(&m.unit), m.mode.as_str(), properties, none);
    let a = &m.ask;
    let (to, path) = (a.bus.as_str(), a.path.as_str());
    let interface = Some(a.interface.as_str());
    let asked = bus.call_method(Some(to), path, interface, a.method.as_str(), &body);
    zbus::block_on(asked).ok().map(drop)
}

/// A unit name no other start of this session uses: `name` with our process number and a count in its slot.
fn unit(name: &str) -> String {
    static STARTED: AtomicU32 = AtomicU32::new(0);
    let n = STARTED.fetch_add(1, Ordering::Relaxed);
    name.replace(SLOT, &format!("{}-{n}", process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::TABLE;

    #[test]
    fn each_start_gets_a_unit_name_of_its_own() {
        let name = &TABLE.as_ref().unwrap().monitor.unit;
        assert_eq!(name.matches(SLOT).count(), 1);
        let (first, second) = (unit(name), unit(name));
        assert_ne!(first, second);
        assert!(!first.contains(SLOT) && first.ends_with(".service"));
    }
}
