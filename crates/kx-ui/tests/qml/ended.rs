//! The app's End ends Qt's loop after the Settings window showed. The window refuses a close so a taskbar close only
//! hides it, and Qt's quit asks every window to close first, so a refused one must not keep the app running.

use super::{TICK_MS, TICKS, timer};
use cxx::UniquePtr;
use cxx_qt_lib::QGuiApplication;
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

/// Opens Settings as the gear key does, waits until it shows, then ends the UI as Quit does: Qt's loop must end with
/// the End's code, past any open tick left queued, not the watchdog's.
pub(crate) fn after_settings(
    app: &mut UniquePtr<QGuiApplication>,
    hub: &Hub,
) -> Result<(), String> {
    hub.settings_ask();
    opened(app, hub)?;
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
