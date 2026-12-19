//! Whether the clipboard holds a copy, asked of a live server: an X one under `xvfb-run`, or a compositor that offers
//! data control. Each runs only with `--ignored` where its server is.

use super::super::link::{open, window};
use super::super::{LinuxClipboard, WaylandClipboard, WaylandClipboardWriter, holds, offered};
use crate::Server;
use kx_module_api::Redacted;
use kx_module_api::ports::{ClipPart, ClipWait, Clipboard as _, ClipboardWriter};
use x11rb::protocol::xproto::{ConnectionExt as _, EventMask};
use x11rb::{CURRENT_TIME, NONE};

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn the_x_clipboard_is_held_only_while_an_app_owns_it() {
    let (x, ids, _) = open().expect("an X server");
    let own = |win| {
        let set = x.conn.set_selection_owner(win, ids.selection, CURRENT_TIME);
        x.done(set).expect("the server takes the owner");
    };
    let clip = LinuxClipboard::new(Server::X11);
    own(NONE);
    assert!(!holds(false) && clip.empty(), "no app owns it");
    own(window(&x, EventMask::NO_EVENT).expect("a window"));
    assert!(holds(false) && !clip.empty());
    if !offered() {
        assert!(holds(true), "without data control the X server is asked");
    }
    own(NONE);
    assert!(!holds(false), "its owner let go");
}

#[test]
#[ignore = "needs a Wayland session with data control, such as KDE's"]
fn the_compositor_holds_our_copy_once_written() {
    assert!(
        offered(),
        "run in a Wayland session whose compositor offers data control"
    );
    let wait = ClipWait {
        open_ms: 100,
        poll_ms: 10,
    };
    let writer = WaylandClipboardWriter::default();
    let copy = ClipPart::Text(Redacted::new("Été مرحبا".to_owned()));
    writer
        .write(&[copy], wait)
        .expect("the compositor takes our copy");
    assert!(holds(true) && !WaylandClipboard.empty());
}
