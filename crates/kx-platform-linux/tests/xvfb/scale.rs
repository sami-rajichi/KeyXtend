//! A new scale while we run: the guard tells of one our windows cannot follow, as on KDE, and of none where a settings
//! manager gives the DPI, as on GNOME.

use super::lift::{cover, lifted};
use super::rig::{Display, guard, me, other};
use kx_platform::ui::WindowGuard;
use kx_platform_linux::x11::X11Guard;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, EventMask, Window};
use x11rb::{CURRENT_TIME, NONE};

/// The DPI at 100 %, as the desktop writes it.
const BASE: u32 = 96;

/// A guard over our window, with another app's window beside it, and each scale the guard tells of.
struct Desk {
    d: Display,
    kb: Window,
    theirs: Window,
    guard: X11Guard,
    told: Receiver<()>,
}

impl Desk {
    /// The desk at 100 %, its watch running.
    fn new(d: Display) -> Self {
        scaled(&d, BASE);
        let kb = d.window("kx-keyboard", me());
        let theirs = d.window("an above window", other());
        let (guard, (tell, told)) = (guard(), channel());
        guard.on_scale(Arc::new(move || tell.send(()).unwrap_or_default()));
        assert_eq!(guard.guard_own(&[], None), Ok(1));
        d.hear(EventMask::SUBSTRUCTURE_NOTIFY);
        Self {
            d,
            kb,
            theirs,
            guard,
            told,
        }
    }

    /// How many scales were told since the last call, once the watch took every change so far: it answers them in turn,
    /// so a lift back of our window comes last.
    fn heard(&self) -> usize {
        cover(&self.d, self.theirs, &[self.kb, self.theirs]);
        assert!(lifted(&self.d, self.kb).is_some(), "the watch caught up");
        self.told.try_iter().count()
    }

    /// Puts the root as it was.
    fn end(self) {
        let d = self.d;
        d.drop_prop(d.atom("_NET_CLIENT_LIST_STACKING"));
        drop(self.guard);
        d.drop_prop(AtomEnum::RESOURCE_MANAGER.into());
        d.gone(&[self.kb, self.theirs]);
    }
}

/// The desktop writes its DPI, as KDE and GNOME both do.
fn scaled(d: &Display, dpi: u32) {
    let text = format!("Xft.antialias:\t1\nXft.dpi:\t{dpi}\n");
    let resources = AtomEnum::RESOURCE_MANAGER.into();
    d.put_text(d.root, resources, AtomEnum::STRING, text.as_bytes());
}

/// `win` owns the settings manager's selection, with `list` as its settings; `NONE` gives the selection up.
fn managed(d: &Display, win: Window, list: &[u8]) {
    if win != NONE {
        let settings = d.atom("_XSETTINGS_SETTINGS");
        d.put_text(win, settings, settings, list);
    }
    let owned = d
        .conn
        .set_selection_owner(win, d.atom("_XSETTINGS_S0"), CURRENT_TIME);
    owned.unwrap().check().unwrap();
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn each_new_scale_is_told_where_nothing_gives_running_programs_the_dpi() {
    let (d, _turn) = Display::open();
    let desk = Desk::new(d);
    assert_eq!(desk.heard(), 0, "nothing changed yet");
    scaled(&desk.d, BASE * 3 / 2);
    assert_eq!(desk.heard(), 1, "KDE's 150 %");
    scaled(&desk.d, BASE * 3 / 2);
    assert_eq!(desk.heard(), 0, "the same scale written again");
    scaled(&desk.d, BASE);
    assert_eq!(desk.heard(), 0, "back to the one we began with");
    desk.end();
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn no_scale_is_told_while_a_settings_manager_gives_the_dpi() {
    let (d, _turn) = Display::open();
    let desk = Desk::new(d);
    managed(&desk.d, desk.theirs, b"\0\0\x07\0Xft/DPI\0");
    scaled(&desk.d, BASE * 2);
    assert_eq!(desk.heard(), 0, "Qt follows GNOME's");
    managed(&desk.d, desk.theirs, b"\x01\0\x0d\0Net/ThemeName\0");
    scaled(&desk.d, BASE * 3 / 2);
    assert_eq!(desk.heard(), 1, "a manager without the DPI, as KDE's");
    managed(&desk.d, NONE, &[]);
    desk.end();
}
