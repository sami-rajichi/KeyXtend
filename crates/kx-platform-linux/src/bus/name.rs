//! Our name, which the desktop's portals must know before they ask about typing; Snip goes without it (`snip::portal`).

use super::Ask;
use crate::wayland::within;
use async_io::Timer;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use zbus::{Connection, Variant};

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("name.toml");

/// The shipped table; a test proves it reads, and one that does not tells no name.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// Whether a question waited already: a start that gets no unit of ours waits once, not at each new link.
static WAITED: AtomicBool = AtomicBool::new(false);

/// The table (`name.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    app: String,
    tell: Ask,
    unit: Unit,
}

/// The systemd unit the desktop puts a program in: where it is read, how it starts and how long it may take.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Unit {
    file: String,
    start: String,
    step_ms: u64,
    most_ms: u64,
}

impl Unit {
    /// Whether a unit in `groups`, the file's text, is one of `app`. A dash inside a name is written `\x2d`, so the unit
    /// of our Settings' menu entry is not.
    fn is_of(&self, app: &str, groups: &str) -> bool {
        let mut units = groups.lines().filter_map(|line| line.rsplit('/').next());
        units.any(|unit| {
            unit.starts_with(&self.start) && unit.split(['-', '@', '.']).any(|part| part == app)
        })
    }

    /// Waits until `read` tells a unit of `app`, for the table's time at most; false when none came.
    async fn wait(&self, app: &str, mut read: impl FnMut() -> String) -> bool {
        let ours = async {
            while !self.is_of(app, &read()) {
                Timer::after(Duration::from_millis(self.step_ms)).await;
            }
        };
        within(Duration::from_millis(self.most_ms), ours)
            .await
            .is_some()
    }
}

impl Table {
    /// Tells the portals on `bus` our name. Where they take none, it waits until `read` tells our unit, unless `waited`
    /// says that a question did.
    async fn known(&self, bus: &Connection, waited: &AtomicBool, read: impl FnMut() -> String) {
        let Self { app, tell, unit } = self;
        let ours = (app, HashMap::<&str, Variant<'_>>::new());
        let (to, interface) = (Some(tell.bus.as_str()), Some(tell.interface.as_str()));
        let (path, method) = (tell.path.as_str(), tell.method.as_str());
        let told = bus.call_method(to, path, interface, method, &ours).await;
        if told.is_err() && !waited.swap(true, Ordering::Relaxed) && !unit.wait(app, read).await {
            tracing::info!("no unit of the desktop names us, so it may ask for typing again");
        }
    }
}

/// Tells the portals on `bus` our name. Where they take none, it waits until the desktop has put us under it.
pub(crate) async fn tell(bus: &Connection) {
    if let Some(t) = TABLE.as_ref() {
        let read = || fs::read_to_string(&t.unit.file).unwrap_or_default();
        t.known(bus, &WAITED, read).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testbus::serve;
    use std::path::Path;

    /// Where GNOME starts a program, and where it puts it a moment later.
    const FIRST: &str = "0::/user.slice/user-1000.slice/user@1000.service/session.slice/org.gnome.Shell@wayland.service";
    const OURS: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-gnome-keyxtend-5378.scope\n";

    #[test]
    fn the_name_is_our_menu_entrys() {
        let menu = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/linux");
        let app = &TABLE.as_ref().unwrap().app;
        assert!(menu.join(app).with_extension("desktop").is_file(), "{app}");
    }

    #[test]
    fn only_a_unit_the_desktop_made_for_us_is_ours() {
        let Table { app, unit, .. } = TABLE.as_ref().unwrap();
        let autostart = "0::/user.slice/app.slice/app-keyxtend@autostart.service";
        assert!(unit.is_of(app, OURS) && unit.is_of(app, autostart));
        let shell = "0::/app.slice/app-org.gnome.Terminal.slice/vte-spawn-1.scope";
        let other = "0::/app.slice/app-gnome-firefox-7.scope";
        let service = "0::/app.slice/keyxtend.service";
        // The menu entry of our Settings is another app to the desktop.
        let settings = "0::/app.slice/app-gnome-keyxtend\\x2dsettings-5378.scope";
        for no in [FIRST, shell, other, service, settings, ""] {
            assert!(!unit.is_of(app, no), "{no}");
        }
    }

    /// A portal that takes no name reads it off our unit, so nothing may be asked before that is there; the next link
    /// finds it there and waits no more.
    #[test]
    #[ignore = "needs its own session bus; run as testbus says"]
    fn a_portal_that_takes_no_name_is_asked_once_our_unit_is_there() {
        let t = TABLE.as_ref().unwrap();
        let _portal = serve(&t.tell.bus, |conn, call| {
            let no = "org.freedesktop.DBus.Error.UnknownInterface";
            zbus::block_on(conn.reply_error(&call.header(), no, &"no")).unwrap();
        });
        let bus = zbus::block_on(Connection::session()).unwrap();
        let waited = AtomicBool::new(false);
        let mut reads = [FIRST, OURS].into_iter();
        zbus::block_on(t.known(&bus, &waited, || reads.next().unwrap().to_owned()));
        assert_eq!(
            reads.next(),
            None,
            "a question may go out before our unit is there"
        );
        zbus::block_on(t.known(&bus, &waited, || unreachable!("it waited again")));
    }

    #[test]
    fn the_first_question_waits_for_our_unit_and_no_longer_than_the_table_says() {
        let Table { app, unit, .. } = TABLE.as_ref().unwrap();
        assert_ne!(fs::read_to_string(&unit.file).unwrap(), "");
        assert!(unit.step_ms > 0 && unit.step_ms < unit.most_ms);
        let quick = |step_ms, most_ms| Unit {
            file: String::new(),
            start: unit.start.clone(),
            step_ms,
            most_ms,
        };
        let mut reads = [FIRST, FIRST, OURS].into_iter();
        let next = || reads.next().unwrap().to_owned();
        assert!(zbus::block_on(quick(0, 60_000).wait(app, next)));
        assert_eq!(reads.next(), None, "it asked before our unit was there");
        assert!(!zbus::block_on(quick(1, 0).wait(app, || FIRST.to_owned())));
    }
}
