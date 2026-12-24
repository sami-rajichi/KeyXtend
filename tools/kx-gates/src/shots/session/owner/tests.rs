//! Tests that a run gives back what it borrowed, over a made-up PC: at its end, after a fault and after a panic.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use super::*;

/// The owner's window and the ground.
const OWN: isize = 11;
const GROUND: isize = 22;

/// A PC in memory.
struct Fake {
    pointer: Cell<Option<Point>>,
    front: Cell<isize>,
    layout: Cell<LayoutId>,
    caps: Cell<bool>,
    /// The owner's window was closed meanwhile.
    closed: Cell<bool>,
    /// The guard has let go, so nothing may take the front or move the pointer.
    stopped: Cell<bool>,
    done: RefCell<Vec<&'static str>>,
}

/// `n` as a window.
fn window(n: isize) -> HWND {
    HWND(std::ptr::without_provenance_mut(n.cast_unsigned()))
}

fn at(x: i32) -> Point {
    Point { x, y: 7 }
}

impl Fake {
    fn new() -> Self {
        Self {
            pointer: Cell::new(Some(at(100))),
            front: Cell::new(OWN),
            layout: Cell::new(LayoutId::new(1)),
            caps: Cell::new(false),
            closed: Cell::new(false),
            stopped: Cell::new(false),
            done: RefCell::default(),
        }
    }

    /// The pointer, the window in front and the layout.
    fn state(&self) -> (Option<Point>, isize, LayoutId) {
        (self.pointer.get(), self.front.get(), self.layout.get())
    }
}

impl Pc for &Fake {
    fn pointer(&self) -> Option<Point> {
        self.pointer.get()
    }

    fn go(&self, _: Point, to: Point) {
        if !self.stopped.get() {
            self.pointer.set(Some(to));
            self.done.borrow_mut().push("pointer");
        }
    }

    fn front(&self) -> HWND {
        window(self.front.get())
    }

    fn there(&self, w: HWND) -> bool {
        w != window(OWN) || !self.closed.get()
    }

    fn raise(&self, w: HWND) -> bool {
        let may = !self.stopped.get();
        if may {
            self.raise_back(w);
        }
        may
    }

    fn raise_back(&self, w: HWND) {
        self.front.set(win::key(w));
    }

    fn layout(&self, _: HWND) -> Option<LayoutId> {
        Some(self.layout.get())
    }

    fn switch(&self, _: HWND, to: LayoutId) -> Result<(), String> {
        self.layout.set(to);
        self.done.borrow_mut().push("layout");
        Ok(())
    }

    fn caps(&self, w: HWND) -> Option<bool> {
        (self.front.get() == win::key(w)).then_some(self.caps.get())
    }

    fn turn_caps(&self) -> Result<(), String> {
        self.caps.set(!self.caps.get());
        Ok(())
    }
}

/// A run that borrows all three, changes them, then does `end`.
fn run(pc: &Fake, end: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let _before = Before::note(pc);
    let tongue = Tongue::note(pc, window(GROUND))?;
    tongue.speak(LayoutId::new(2))?;
    pc.pointer.set(Some(at(900)));
    assert_eq!(pc.state(), (Some(at(900)), GROUND, LayoutId::new(2)));
    end()
}

#[test]
fn everything_comes_back_at_the_end_after_a_fault_and_after_a_panic() {
    let mine = Fake::new().state();
    let ends: [fn() -> Result<(), String>; 3] = [
        || Ok(()),
        || Err("a fault".into()),
        || resume_unwind(Box::new("a panic")),
    ];
    for (n, end) in ends.into_iter().enumerate() {
        let pc = Fake::new();
        let _ = catch_unwind(AssertUnwindSafe(|| run(&pc, end)));
        assert_eq!(pc.state(), mine, "{n}");
        assert_eq!(*pc.done.borrow(), ["layout", "layout", "pointer"], "{n}");
    }
}

#[test]
fn caps_lock_goes_off_after_a_scene_that_left_it_on_and_stays_when_it_was_the_owners() {
    let pc = Fake::new();
    let ended = run(&pc, || {
        pc.caps.set(true);
        pc.stopped.set(true);
        Err("the owner clicked".into())
    });
    assert!(ended.is_err() && !pc.caps.get());
    let pc = Fake::new();
    pc.caps.set(true);
    assert_eq!(run(&pc, || Ok(())), Ok(()));
    assert!(pc.caps.get(), "it was on before the run");
}

#[test]
fn once_the_owner_took_the_mouse_the_window_and_layout_come_back_and_the_pointer_stays() {
    let pc = Fake::new();
    let ended = run(&pc, || {
        pc.stopped.set(true);
        Err("the owner clicked".into())
    });
    assert!(ended.is_err());
    assert_eq!(pc.state(), (Some(at(900)), OWN, LayoutId::new(1)));
}

#[test]
fn a_window_that_went_and_a_hidden_pointer_are_left_alone() {
    let pc = Fake::new();
    let ended = run(&pc, || {
        pc.closed.set(true);
        pc.pointer.set(None);
        Ok(())
    });
    assert_eq!(ended, Ok(()));
    assert_eq!(pc.state(), (None, GROUND, LayoutId::new(1)));
}

#[test]
fn a_ground_that_does_not_come_to_the_front_changes_nothing() {
    let pc = Fake::new();
    pc.stopped.set(true);
    assert!(run(&pc, || Ok(())).is_err());
    assert_eq!(pc.state(), Fake::new().state());
    assert!(pc.done.borrow().is_empty());
}
