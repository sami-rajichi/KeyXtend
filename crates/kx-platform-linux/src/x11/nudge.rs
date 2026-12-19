//! The answer to a new scale (P15): `KWin` leaves a window no manager manages where it lay in the old scale until it
//! moves (Plasma 6.6), which put half the keyboard off the screen. So each of ours moves by one pixel and back.

use super::conn::X;
use super::ops::shown;
use super::order::each;
use kx_platform::ui::UiError;
use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt as _, Window};

/// Moves each of our shown unmanaged windows by one pixel and back.
///
/// # Errors
/// `Refused` when the server refuses, but for a window gone meanwhile.
pub(super) fn nudge(x: &X) -> Result<(), UiError> {
    let ids = shown(x, &[], None)?.into_iter().map(|s| s.id);
    let free: Vec<Window> = ids.filter(|&w| x.unmanaged(w).unwrap_or(false)).collect();
    each(&free, x.table.codes.gone, |w| step(x, w)).map(drop)
}

/// Moves `win` by one pixel and back.
fn step(x: &X, win: Window) -> Result<(), UiError> {
    let at = i32::from(x.reply(x.conn.get_geometry(win))?.x);
    for to in [at.saturating_add(1), at] {
        let aux = ConfigureWindowAux::new().x(to);
        x.done(x.conn.configure_window(win, &aux))?;
    }
    Ok(())
}
