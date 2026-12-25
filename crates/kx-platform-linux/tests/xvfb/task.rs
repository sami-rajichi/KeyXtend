//! The Settings window's class on a live X server: its own before it shows and after, and no other window's.

use crate::rig::{Display, me, other};
use kx_platform::ui::{TaskButton, TrayImage, UiError};
use kx_platform_linux::x11::X11TaskButton;
use x11rb::protocol::xproto::AtomEnum;

/// The name of Settings' desktop file, as a class holds it.
const CLASS: &[u8] = b"keyxtend-settings\0keyxtend-settings\0";

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn settings_gets_the_class_of_its_desktop_file_shown_or_not_and_no_other_window_does() {
    let (d, _turn) = Display::open();
    let (button, none) = (
        X11TaskButton::default(),
        TrayImage::new(1, 1, vec![0; 4]).unwrap(),
    );
    assert_eq!(button.dress("Settings", &none), Err(UiError::NoWindow));
    let (shown, hidden) = (d.window("Settings", me()), d.unshown("Settings", me()));
    let (kb, theirs) = (d.window("kx-keyboard", me()), d.window("Settings", other()));
    assert_eq!(button.dress("Settings", &none), Ok(()));
    for w in [shown, hidden] {
        assert_eq!(d.bytes(w, AtomEnum::WM_CLASS), CLASS);
        for prop in ["_KDE_NET_WM_DESKTOP_FILE", "_GTK_APPLICATION_ID"] {
            assert_eq!(d.bytes(w, d.atom(prop)), b"keyxtend-settings", "{prop}");
        }
    }
    for w in [kb, theirs] {
        assert_eq!(d.bytes(w, AtomEnum::WM_CLASS), b"");
    }
    button.undress("Settings");
    assert_eq!(
        d.bytes(shown, AtomEnum::WM_CLASS),
        CLASS,
        "it stays the window's"
    );
    d.gone(&[shown, hidden, kb, theirs]);
}
