//! Tapping such a key on Linux: at once, or from a thread that waits for the click to end, so a slow one never holds the
//! keyboard.

use crate::inject::{Route, TABLE, none_sent, press_on};
use crate::x11::X;
use kx_module_api::ports::{InjectError, Scan};
use std::sync::Arc;
use std::thread;
use x11rb::protocol::xproto::{ConnectionExt as _, KeyButMask};

/// The thread that waits for the click to end.
const THREAD: &str = "kx-lone-key";

/// Taps `key` alone on `route`, once no mouse button is down on `x` when it is a key that waits for that.
pub(in crate::inject) fn tap<R: Route + 'static>(
    route: &Arc<R>,
    x: impl FnOnce() -> Option<Arc<X>>,
    key: Scan,
) -> Result<(), InjectError> {
    let table = TABLE.as_ref().map(|t| &t.alone).filter(|a| a.waits(key));
    let clicked = table.and_then(|t| Some((t, x().filter(|x| pressed(x))?)));
    let Some((table, x)) = clicked else {
        return press_on(&**route, &[], key);
    };
    let route = Arc::clone(route);
    let later = move || {
        let up = table.released(|| pressed(&x), thread::sleep);
        if !up || press_on(&*route, &[], key).is_err() {
            tracing::warn!("a key tapped alone was not sent");
        }
    };
    let started = thread::Builder::new().name(THREAD.into()).spawn(later);
    started.map(drop).map_err(|_| none_sent(1))
}

/// True while a mouse button is down; false when the server will not say.
fn pressed(x: &X) -> bool {
    let buttons = KeyButMask::BUTTON1 | KeyButMask::BUTTON2 | KeyButMask::BUTTON3;
    let asked = x.reply(x.conn.query_pointer(x.root));
    asked.is_ok_and(|p| u16::from(p.mask) & u16::from(buttons) != 0)
}
