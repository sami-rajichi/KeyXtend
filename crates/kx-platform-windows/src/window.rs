//! Our windows' guard: they stay on top and never take the focus, and clicks may pass through them.
//! Which styles the guard keeps, in what order it guards and the entry watch's rules are pure and tested everywhere; the
//! OS calls are in `win`.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "The style, order and entry rules serve only the Windows guard in win."
    )
)]

mod band;
#[cfg(windows)]
mod cap;
#[cfg(windows)]
pub(crate) mod entry;
#[cfg(windows)]
mod focus;
#[cfg(windows)]
mod guard;
mod last;
mod memo;
#[cfg(windows)]
mod pages;
#[cfg(windows)]
pub(crate) mod prop;
#[cfg(windows)]
mod shape;
#[cfg(windows)]
mod shield;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod top;
mod watch;
#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use focus::{foreground, give_back, last_front, note};
#[cfg(windows)]
pub use guard::guarded;
pub(crate) use last::Traits;
#[cfg(windows)]
pub(crate) use pages::{paging, whose};
#[cfg(windows)]
pub use shape::shape;
#[cfg(windows)]
pub use win::{WinGuard, from_raw, guard_own, is_ours, own_bounds, own_titled, own_windows, title};
#[cfg(windows)]
pub(crate) use win::{cloaked, ex_of, on_ours, shell, top_level, traits, visible, window_at};

/// `WS_EX_TOPMOST`: above every window that is not topmost.
const WS_EX_TOPMOST: u32 = 0x0000_0008;
/// `WS_EX_TRANSPARENT`: clicks go to the window below.
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
/// `WS_EX_TOOLWINDOW`: no taskbar button and no Alt+Tab entry.
pub(crate) const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
/// `WS_EX_APPWINDOW`: a taskbar button even for an owned window.
const WS_EX_APPWINDOW: u32 = 0x0004_0000;
/// `WS_EX_LAYERED`: needed with `WS_EX_TRANSPARENT` for clicks to pass through.
const WS_EX_LAYERED: u32 = 0x0008_0000;
/// `WS_EX_NOACTIVATE`: a click never gives the window the focus.
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

/// Extended styles every guarded window keeps: no focus, on top, no taskbar button.
/// Each such window must start topmost (Qt's `WindowStaysOnTopHint`), as guarding a plain hidden one can leave it below
/// the topmost band; Settings is spared.
pub const KEPT: u32 = WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
/// Extended styles that let clicks pass through a window; a guarded window keeps them only if it had both at first.
pub const THROUGH: u32 = WS_EX_LAYERED | WS_EX_TRANSPARENT;

/// The kept styles a style change sets; topmost comes only from `SetWindowPos`.
const STYLED: u32 = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;

/// True when extended style `ex` holds the kept styles a style change sets.
fn holds_kept(ex: u32) -> bool {
    ex & STYLED == STYLED
}

/// True when extended style `ex` lets clicks pass through.
#[must_use]
pub fn is_through(ex: u32) -> bool {
    ex & THROUGH == THROUGH
}

/// The extended style a guarded window may take when it asks for `new`; `through` says whether it let clicks pass
/// through when the guard first saw it.
#[must_use]
pub fn kept_ex(new: u32, through: bool) -> u32 {
    let kept = new | KEPT;
    if through {
        kept | THROUGH
    } else {
        kept & !WS_EX_TRANSPARENT
    }
}

/// Windows listed front first, in guard order: each guard lifts its window to the top, so the front one
/// comes last. A window just shown may sit below the others; `is_top` marks it to come last of all.
#[must_use]
pub fn guard_order<T>(mut front_first: Vec<T>, is_top: impl Fn(&T) -> bool) -> Vec<T> {
    front_first.reverse();
    let (mut rest, tops): (Vec<T>, Vec<T>) = front_first.into_iter().partition(|w| !is_top(w));
    rest.extend(tops);
    rest
}

/// Which of `windows`, each with its owner and whether its title is spared, a guard run leaves alone: a spared one,
/// the window that owns it, as its shadow, and the windows it owns, as its tip.
fn spared<T: Copy + PartialEq>(windows: &[(T, Option<T>, bool)]) -> Vec<bool> {
    let named = || windows.iter().filter(|w| w.2);
    let owns_one = |w: T| named().any(|n| n.1 == Some(w));
    let owned = |o: Option<T>| o.is_some_and(|o| named().any(|n| n.0 == o));
    let left = |&(w, owner, own): &(T, Option<T>, bool)| own || owns_one(w) || owned(owner);
    windows.iter().map(left).collect()
}

/// A window of process `pid` is ours when we are process `me`, unless it is the console host's window,
/// which reports our process in a console build.
fn ours_by(pid: u32, me: u32, console: bool) -> bool {
    pid == me && !console
}

/// The focus goes back only while one of ours is in front and it is not the one that keeps it, so we never take the
/// focus from another app, nor from Settings on a guard run (ADR-0064).
fn should_give_back(ours_in_front: bool, kept_in_front: bool) -> bool {
    ours_in_front && !kept_in_front
}

#[cfg(test)]
mod rules {
    use super::band::{is_top, to_lift};
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn a_guarded_window_keeps_its_styles_and_a_click_through_one_stays_so() {
        assert_eq!(kept_ex(0, false), KEPT, "other windows keep taking clicks");
        assert_eq!(kept_ex(0, true), KEPT | THROUGH);
        assert_eq!(
            kept_ex(WS_EX_LAYERED, false),
            KEPT | WS_EX_LAYERED,
            "Qt's layered keyboard"
        );
        let other = 0x0000_0100;
        assert_eq!(
            kept_ex(other, false),
            other | KEPT,
            "other asked styles stay"
        );
    }

    #[test]
    fn the_kept_styles_hold_with_no_focus_and_tool_whatever_the_topmost_bit() {
        assert!(holds_kept(KEPT) && holds_kept(KEPT & !WS_EX_TOPMOST));
        assert!(holds_kept(KEPT | THROUGH));
        assert!(!holds_kept(0) && !holds_kept(WS_EX_TOOLWINDOW | WS_EX_TOPMOST));
        assert!(!holds_kept(WS_EX_NOACTIVATE));
    }

    #[test]
    fn a_window_that_took_clicks_at_first_refuses_click_through_later() {
        assert_eq!(kept_ex(THROUGH, false), KEPT | WS_EX_LAYERED);
        assert_eq!(kept_ex(WS_EX_TRANSPARENT, false), KEPT);
    }

    #[test]
    fn only_both_click_through_bits_let_clicks_through() {
        assert!(is_through(THROUGH | KEPT));
        assert!(!is_through(WS_EX_LAYERED), "layered alone");
        assert!(!is_through(WS_EX_TRANSPARENT), "transparent alone");
    }

    proptest! {
        #[test]
        fn a_kept_style_holds_the_guards_styles_and_the_first_click_through(new: u32, through: bool) {
            let kept = kept_ex(new, through);
            let rest = !(KEPT | THROUGH);
            prop_assert_eq!(kept & KEPT, KEPT);
            prop_assert_eq!(is_through(kept), through);
            prop_assert_eq!(kept & rest, new & rest, "other styles stay as asked");
            prop_assert_eq!(to_lift(&[(is_top(kept), false)]), None, "a kept style is topmost");
        }
    }

    #[test]
    fn the_kept_styles_are_no_focus_top_and_tool() {
        assert_eq!(KEPT, 0x0800_0088);
        assert_eq!(THROUGH, 0x0008_0020);
        assert_eq!(KEPT & THROUGH, 0, "the two sets never overlap");
    }

    #[test]
    fn guarding_goes_back_to_front_so_the_front_window_stays_in_front() {
        assert_eq!(guard_order(vec![3, 2, 1], |_| false), vec![1, 2, 3]);
        assert_eq!(guard_order(Vec::<u8>::new(), |_| true), b"");
    }

    #[test]
    fn the_window_just_shown_is_guarded_last_so_it_ends_on_top() {
        assert_eq!(guard_order(vec![3, 2, 1], |&w| w == 2), vec![1, 3, 2]);
        assert_eq!(guard_order(vec![3, 2, 1], |&w| w == 1), vec![2, 3, 1]);
    }

    #[test]
    fn a_spared_window_its_shadow_and_its_tip_are_left_alone() {
        let (kb, kb_shadow, screen, bar, bar_shadow, tip) = (1, 2, 3, 4, 5, 6);
        let windows = [
            (tip, Some(bar), false),
            (bar, Some(bar_shadow), true),
            (bar_shadow, None, false),
            (screen, None, true),
            (kb, Some(kb_shadow), false),
            (kb_shadow, None, false),
        ];
        let left = [true, true, true, true, false, false];
        assert_eq!(
            spared(&windows),
            left,
            "the keyboard and its shadow stay guarded"
        );
        assert_eq!(spared(&[(kb, None, false)]), [false], "nothing spared");
        assert_eq!(spared::<u8>(&[]), [false; 0]);
    }

    #[test]
    fn the_console_window_and_other_programs_are_not_ours() {
        assert!(ours_by(7, 7, false));
        assert!(!ours_by(7, 7, true), "the console host's window");
        assert!(!ours_by(8, 7, false), "another process");
    }

    #[test]
    fn the_focus_goes_back_only_from_ours_and_never_from_the_window_that_keeps_it() {
        assert!(should_give_back(true, false));
        assert!(!should_give_back(false, false), "another app is in front");
        assert!(
            !should_give_back(true, true),
            "Settings keeps it through a guard run"
        );
    }
}
