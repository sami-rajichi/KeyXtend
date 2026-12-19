//! Placing our windows by title: one lifted alone over every other, one laid just under another of ours.

use super::rig::{Display, guard, me, other};
use kx_platform::ui::{UiError, WindowGuard};

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_lifted_alone_goes_over_every_other() {
    let (d, _turn) = Display::open();
    let settings = d.window("Settings", me());
    let theirs = d.window("an editor", other());
    let guard = guard();
    assert_eq!(guard.lift_alone("Settings"), Ok(()));
    assert_eq!(d.stack().last(), Some(&settings));
    assert_eq!(guard.lift_alone("no such window"), Err(UiError::NoWindow));
    d.gone(&[settings, theirs]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_window_laid_under_another_of_ours_lies_just_below_it() {
    let (d, _turn) = Display::open();
    let kb = d.window("kx-keyboard", me());
    let theirs = d.window("an editor", other());
    let frozen = d.window("kx-snip-frozen", me());
    let guard = guard();
    assert_eq!(guard.lay_under("kx-snip-frozen", "kx-keyboard"), Ok(()));
    let stack = d.stack();
    let at = |w| stack.iter().position(|&s| s == w);
    assert_eq!(at(frozen).map(|i| i + 1), at(kb), "just below the keyboard");
    let gone = guard.lay_under("kx-snip-frozen", "no such window");
    assert_eq!(gone, Err(UiError::NoWindow));
    d.gone(&[kb, theirs, frozen]);
}
