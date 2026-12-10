//! Tests of `g8 lang`'s switch plan and its rotation through G8's own window.

use std::cell::{Cell, RefCell};

use super::*;
use crate::g8lang::Tap;

const EN: LayoutId = LayoutId::new(0x0409_0409);
const FR: LayoutId = LayoutId::new(0x040C_040C);
const AR: LayoutId = LayoutId::new(0x1C01_1C01);

#[test]
fn thirty_switches_go_round_en_fr_ar_marking_each_languages_first() {
    let p = plan(3, 30);
    assert_eq!(p.len(), 30);
    assert_eq!(
        p.iter().map(|s| s.at).collect::<Vec<_>>(),
        (1..=30).collect::<Vec<_>>()
    );
    let order: Vec<usize> = p.iter().map(|s| s.lang).collect();
    assert_eq!(&order[..7], [0, 1, 2, 0, 1, 2, 0]);
    assert_eq!(order[29], 2, "the last goes to the third language");
    let firsts: Vec<usize> = p.iter().filter(|s| s.first).map(|s| s.at).collect();
    assert_eq!(firsts, [1, 2, 3], "one first switch per language");
}

#[test]
fn a_plan_with_no_language_switches_nothing() {
    assert!(plan(0, 30).is_empty());
    assert!(plan(3, 0).is_empty());
}

/// A session that types in the layout last asked, counting how often the layout in front is read.
struct Session {
    now: Cell<LayoutId>,
    fronts: Cell<usize>,
    asked: RefCell<Vec<LayoutId>>,
}

impl Own for Session {
    type Window = ();

    fn open(&self, _: Tap) -> Result<(), String> {
        Ok(())
    }

    fn front(&self, (): &()) -> Result<(), String> {
        Ok(())
    }

    fn layout(&self, (): &()) -> Option<LayoutId> {
        Some(self.now.get())
    }

    fn ask(&self, (): &(), id: LayoutId) -> Result<(), String> {
        self.asked.borrow_mut().push(id);
        self.now.set(id);
        Ok(())
    }

    fn close(&self, (): ()) {}

    fn in_front(&self) -> Option<LayoutId> {
        self.fronts.set(self.fronts.get() + 1);
        Some(self.now.get())
    }
}

#[test]
fn each_switch_asks_its_layout_then_reads_memory_without_reading_the_front() {
    let s = Session {
        now: Cell::new(AR),
        fronts: Cell::default(),
        asked: RefCell::default(),
    };
    let mut steps = Vec::new();
    let mut read = |step: &str| {
        steps.push(step.to_string());
        Ok(mem(f64::from(u32::try_from(steps.len()).expect("few"))))
    };
    let got = rotate(&s, &(), &[EN, FR, AR], &plan(3, 4), &mut read).expect("ran");
    assert_eq!(*s.asked.borrow(), [EN, FR, AR, EN]);
    assert_eq!(steps, ["switch 1", "switch 2", "switch 3", "switch 4"]);
    assert_eq!(
        got.iter().map(|w| w.memory.commit_mb).collect::<Vec<_>>(),
        [1.0, 2.0, 3.0, 4.0]
    );
    assert_eq!(
        s.fronts.get(),
        0,
        "the check pass reads the keyboard instead"
    );
    assert_eq!(got[3].lang, 0, "round again");
}

#[test]
fn a_switch_that_fails_ends_the_rotation_naming_it() {
    let s = Session {
        now: Cell::new(AR),
        fronts: Cell::default(),
        asked: RefCell::default(),
    };
    let mut read = |step: &str| {
        if step.ends_with('2') {
            return Err("no process".to_string());
        }
        Ok(mem(1.0))
    };
    let e = rotate(&s, &(), &[EN, FR], &plan(2, 3), &mut read).expect_err("broke");
    assert!(e.contains("switch 2") && e.contains("no process"), "{e}");
}

/// A reading of `mb` working set and commit.
fn mem(mb: f64) -> Memory {
    Memory {
        working_mb: mb,
        commit_mb: mb,
    }
}
