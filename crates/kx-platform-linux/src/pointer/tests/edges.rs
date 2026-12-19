//! A mouse is taken only at rest, and the hook is free before its end is heard (ADR-0107).

use super::super::edges::{Mouse, run, take};
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};

/// A mouse that answers `down` from a list and notes each grab; a grab may be refused.
#[derive(Default)]
struct Fake {
    down: RefCell<Vec<bool>>,
    grabs: RefCell<Vec<bool>>,
    refused: Cell<bool>,
}

impl Fake {
    /// A mouse whose `down` gives `answers` in order.
    fn new(answers: &[bool]) -> Self {
        Self {
            down: RefCell::new(answers.to_vec()),
            ..Self::default()
        }
    }
}

impl Mouse for Fake {
    type Err = &'static str;

    fn down(&self) -> Result<bool, Self::Err> {
        Ok(self.down.borrow_mut().remove(0))
    }

    fn grab(&self, on: bool) -> Result<(), Self::Err> {
        if self.refused.get() {
            return Err("held elsewhere");
        }
        self.grabs.borrow_mut().push(on);
        Ok(())
    }
}

#[test]
fn a_mouse_at_rest_is_taken() {
    let m = Fake::new(&[false, false]);
    assert_eq!(take(&m), Ok(true));
    assert_eq!(*m.grabs.borrow(), [true]);
}

#[test]
fn a_mouse_with_a_button_down_is_left_to_the_desktop_until_it_comes_up() {
    let m = Fake::new(&[true, false, false]);
    assert_eq!(take(&m), Ok(false));
    assert!(
        m.grabs.borrow().is_empty(),
        "the desktop hears the release itself"
    );
    assert_eq!(take(&m), Ok(true));
}

#[test]
fn a_press_that_came_as_the_mouse_was_taken_gives_it_back() {
    let m = Fake::new(&[false, true]);
    assert_eq!(take(&m), Ok(false));
    assert_eq!(*m.grabs.borrow(), [true, false]);
}

#[test]
fn a_mouse_held_elsewhere_is_refused() {
    let m = Fake::new(&[false]);
    m.refused.set(true);
    assert_eq!(take(&m), Err("held elsewhere"));
}

/// Notes, as it drops, whether the hook was free by then.
struct Heard<'a>(&'a AtomicBool, &'a Cell<Option<bool>>);

impl Drop for Heard<'_> {
    fn drop(&mut self) {
        self.1.set(Some(!self.0.load(Ordering::Acquire)));
    }
}

#[test]
fn the_hook_is_free_before_its_end_is_heard_after_a_panic_too() {
    for panics in [false, true] {
        let (busy, free) = (AtomicBool::new(true), Cell::new(None));
        let work = || assert!(!panics, "a fault in the run");
        let ran = catch_unwind(AssertUnwindSafe(|| run(&busy, Heard(&busy, &free), work)));
        assert_eq!(ran.is_err(), panics);
        assert_eq!(free.get(), Some(true), "a start right after it is taken");
    }
}
