//! The app's End ends Qt's loop after the Settings window showed. The window refuses a close so a taskbar close only
//! hides it, and Qt's quit asks every window to close first, so a refused one must not keep the app running.

use super::{TICK_MS, TICKS, timer};
use cxx::UniquePtr;
use cxx_qt_lib::QGuiApplication;
use kx_platform_fake::FakeTaskButton;
use kx_ui::Hub;

/// Where the timers say they are loaded from.
const OPEN_URL: &str = "qrc:/kx-ui-tests/settings-open.qml";
const WATCH_URL: &str = "qrc:/kx-ui-tests/end-watch.qml";
/// How long the End gets to end Qt's loop, in ms.
const WATCH_MS: u32 = 5000;
/// The code each timer ends Qt's loop with, and the one the app's End gives; each differs, so the code names who ended
/// it.
const OPENED: i32 = 5;
const STUCK: i32 = 6;
const ENDED: i32 = 0;
/// The large icon's side, Settings' drawing's own units, a point of its blue keycap and one of its clear corner, as
/// `tst_app_icon.qml` reads them, and that blue.
const LARGE: usize = 256;
const UNITS: usize = 64;
const KEYCAP: (usize, usize) = (58, 38);
const CORNER: (usize, usize) = (60, 4);
const BLUE: [u8; 4] = [0x00, 0x63, 0xbf, 0xff];
/// How many runs of the loop may end with an open tick left queued, before the End or the watchdog ends it.
const LEFT_OVER: usize = 10;

/// Runs Qt's loop tick by tick, as the tray check does, until the hub hears Settings open; an error if it never does.
fn opened(app: &mut UniquePtr<QGuiApplication>, hub: &Hub) -> Result<(), String> {
    let _ticks = timer(TICK_MS, OPENED, OPEN_URL, true)?;
    for _ in 0..TICKS {
        if hub.settings_is_open() {
            return Ok(());
        }
        app.as_mut().map(|a| a.exec());
    }
    Err("the Settings window did not open".into())
}

/// The open window has the one taskbar button, under its title, with Settings' drawing at the large side: its blue
/// keycap is there, and its corner is clear.
fn dressed(hub: &Hub, task: &FakeTaskButton) -> Result<(), String> {
    let shown = task.dressed();
    let [(title, icon)] = shown.as_slice() else {
        return Err(format!(
            "{} taskbar buttons, not Settings' one",
            shown.len()
        ));
    };
    let side = usize::try_from(icon.width()).map_err(|e| e.to_string())?;
    // A point of the drawing, which is `UNITS` wide, as its pixel's first byte.
    let at = |(x, y): (usize, usize)| (y * side / UNITS * side + x * side / UNITS) * 4;
    let pixel = |p| icon.rgba().get(at(p)..at(p) + 4);
    let clear = pixel(CORNER).is_some_and(|c| c[3] == 0);
    if *title == hub.settings_title() && side == LARGE && clear && pixel(KEYCAP) == Some(&BLUE) {
        return Ok(());
    }
    let face = pixel(KEYCAP);
    Err(format!(
        "{title:?} has a {side} pixel icon whose keycap is {face:?}"
    ))
}

/// Opens Settings as the gear key does, waits until it shows, then ends the UI as Quit does: Qt's loop must end with
/// the End's code, past any open tick left queued, not the watchdog's.
pub(crate) fn after_settings(
    app: &mut UniquePtr<QGuiApplication>,
    hub: &Hub,
    task: &FakeTaskButton,
) -> Result<(), String> {
    hub.settings_ask();
    opened(app, hub)?;
    dressed(hub, task)?;
    hub.end_ui();
    let _watch = timer(WATCH_MS, STUCK, WATCH_URL, false)?;
    for _ in 0..LEFT_OVER {
        match app.as_mut().map(|a| a.exec()) {
            Some(ENDED) => return Ok(()),
            Some(OPENED) => {}
            Some(STUCK) => return Err("the End did not end Qt's loop after Settings showed".into()),
            other => {
                return Err(format!(
                    "Qt's loop ended with {other:?}, not the End's {ENDED}"
                ));
            }
        }
    }
    Err("the loop kept ending with open ticks left over".into())
}
