//! One pixel of ours under every app window (ADR-0092): GNOME draws unmanaged windows as they came on screen, and takes
//! the order X11 holds only when it finds one under a managed window (Mutter's `sync_actor_stacking`).

use super::conn::X;
use kx_platform::ui::UiError;
use x11rb::COPY_FROM_PARENT;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    ConfigureWindowAux, ConnectionExt as _, CreateWindowAux, StackMode, Window, WindowClass,
};

/// Its place, just off the first screen's corner, where it covers nothing.
const AT: i16 = -1;

/// Puts `x`'s floor window under every other one, made at the first call; it goes with the connection. Call it before
/// each restack, as GNOME lifts it once as it shows. A refusal leaves the order as GNOME draws it.
pub(super) fn sink(x: &X) {
    let Some(floor) = *x.floor.get_or_init(|| made(x).ok()) else {
        return;
    };
    let down = ConfigureWindowAux::new().stack_mode(StackMode::BELOW);
    let _ = x.done(x.conn.configure_window(floor, &down));
}

/// A shown window of one pixel that no window manager manages.
fn made(x: &X) -> Result<Window, UiError> {
    let lost = |_| UiError::Refused(x.table.codes.lost);
    let win = x.conn.generate_id().map_err(lost)?;
    let free = CreateWindowAux::new().override_redirect(1);
    let class = WindowClass::INPUT_OUTPUT;
    let visual = COPY_FROM_PARENT;
    x.done(
        x.conn
            .create_window(0, win, x.root, AT, AT, 1, 1, 0, class, visual, &free),
    )?;
    x.done(x.conn.map_window(win))?;
    Ok(win)
}
