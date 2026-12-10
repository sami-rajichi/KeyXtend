//! The last front window on the real desktop: never ours, never a window out of reach, and noting ours changes
//! nothing. No test changes the focus.

use windows::Win32::Foundation::HWND;

use super::super::focus::{last_front, note};
use super::super::win::{is_ours, shell, top_level, traits};
use super::{Hidden, WinGuard};
use crate::uia::class_of;
use kx_platform::ui::WindowGuard;

#[test]
fn our_hidden_window_and_a_gone_one_are_out_of_reach() {
    let window = Hidden::new("KeyXtend test: last front");
    let ours = traits(window.0);
    assert!(ours.ours && !ours.visible, "{ours:?}");
    assert!(!ours.typable() && !ours.listed());
    let gone = traits(HWND::default());
    assert!(!gone.typable() && !gone.listed(), "{gone:?}");
}

/// The classes of the shell's desktop windows: Program Manager and the wallpaper workers.
const DESKTOP_CLASSES: [&str; 2] = ["Progman", "WorkerW"];

#[test]
fn the_desktop_is_never_listed_nor_given_the_focus() {
    let desktop = |w: &HWND| *w == shell() || DESKTOP_CLASSES.contains(&class_of(*w).as_str());
    for window in top_level().into_iter().filter(desktop) {
        let t = traits(window);
        assert!(!t.typable() && !t.listed(), "{} {t:?}", class_of(window));
    }
    let shown = traits(shell());
    assert!(shell().is_invalid() || shown.desktop, "{shown:?}");
}

#[test]
fn the_last_front_window_is_another_apps_window_in_reach_even_after_ours_is_noted() {
    let window = Hidden::new("KeyXtend test: noted");
    note(window.0);
    note(HWND::default());
    if let Some(front) = last_front() {
        assert!(!is_ours(front), "never ours");
        assert!(traits(front).typable(), "{:?}", traits(front));
    }
    let token = WinGuard.last_front();
    assert!(
        token.is_none_or(|t| t.raw() != 0),
        "a null window is never a token"
    );
}
