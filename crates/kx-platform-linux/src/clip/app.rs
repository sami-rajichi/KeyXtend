//! The app behind a copy on X11: the process of the window that owns the selection, as the server knows it (`XRes`), by
//! its program's file name. On Wayland the owner is the compositor, so no app is told.

use super::TABLE;
use crate::inject::program_of;
use crate::x11::X;
use kx_module_api::ports::AppRef;
use x11rb::protocol::res::{ClientIdMask, ClientIdSpec, ConnectionExt as _};
use x11rb::protocol::xproto::Window;

/// The app whose process made `owner`.
pub(super) fn of(x: &X, owner: Window) -> Option<AppRef> {
    let spec = ClientIdSpec {
        client: owner,
        mask: ClientIdMask::LOCAL_CLIENT_PID,
    };
    let known = x.reply(x.conn.res_query_client_ids(&[spec])).ok()?;
    let pid = *known.ids.first()?.value.first()?;
    let program = program_of(pid)?;
    let chars = TABLE.as_ref()?.app.name_chars;
    Some(AppRef {
        id: program.to_lowercase(),
        name: program.chars().take(chars).collect(),
    })
}
