//! Why a start had no mouse: the setup, a refusal with the kernel's code, or no mouse at all.

use super::super::met::{Met, had};
use super::table;
use kx_module_api::ports::HookError;

/// The kernel's codes: no such file, no such device, no right, and held by another program.
const NOENT: i32 = 2;
const NODEV: i32 = 19;
const ACCES: i32 = 13;
const PERM: i32 = 1;
const BUSY: i32 = 16;

/// A step's answer in these tests: the device and its copy need no form.
type Step<T> = Result<T, i32>;

/// What a start answers after one device took these steps and no other was there.
fn start(open: Step<Option<()>>, copy: Step<()>, grab: Step<bool>, setup_due: bool) -> HookError {
    let t = table();
    let mut met = Met::default();
    match had(t, || open, |()| copy, |()| grab) {
        Ok(one) => assert_eq!(one, None, "no mouse was had"),
        Err(code) => met.note(t, code),
    }
    met.refusal(setup_due)
}

#[test]
fn a_mouse_is_had_with_its_copy_also_while_something_on_it_is_down() {
    for ours in [true, false] {
        let one = had(table(), || Ok(Some('m')), |_| Ok('c'), |_| Ok(ours));
        assert_eq!(one, Ok(Some(('m', 'c', ours))));
    }
}

#[test]
fn a_mouse_another_program_holds_is_refused_and_never_called_missing() {
    for due in [true, false] {
        let end = start(Ok(Some(())), Ok(()), Err(BUSY), due);
        assert_eq!(end, HookError::Refused(BUSY), "no setup helps: {due}");
    }
}

#[test]
fn a_mouse_with_no_door_for_its_copy_is_refused_and_never_called_missing() {
    for code in [NOENT, NODEV] {
        let end = start(Ok(Some(())), Err(code), Ok(true), false);
        assert_eq!(end, HookError::Refused(code));
    }
}

#[test]
fn a_mouse_the_system_keeps_from_us_asks_for_the_setup_only_while_its_rule_is_missing() {
    for code in [ACCES, PERM] {
        for (open, copy) in [(Err(code), Ok(())), (Ok(Some(())), Err(code))] {
            assert_eq!(start(open, copy, Ok(true), true), HookError::Setup);
            assert_eq!(start(open, copy, Ok(true), false), HookError::Refused(code));
        }
    }
}

#[test]
fn a_touchpad_alone_or_a_mouse_pulled_out_meanwhile_is_no_mouse() {
    for due in [true, false] {
        assert_eq!(start(Ok(None), Ok(()), Ok(true), due), HookError::NoMouse);
        for code in [NOENT, NODEV] {
            assert_eq!(start(Err(code), Ok(()), Ok(true), due), HookError::NoMouse);
        }
        assert_eq!(
            start(Ok(Some(())), Ok(()), Err(NODEV), due),
            HookError::NoMouse
        );
    }
}
