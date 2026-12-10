//! The keyboard's Shift around G7's typing: a Shift latched before refuses the run, and one the clicks left latched is
//! let go, also after a failure or a panic.

/// The keyboard's Shift as G7 reads it and lets it go.
pub trait Shift {
    /// Whether Shift is latched now.
    fn latched(&self) -> Result<bool, String>;
    /// Lets go of a latched Shift, also after the mouse guard's stop.
    fn let_go(&self) -> Result<(), String>;
}

/// Why typing never starts over a latched Shift, which G7 leaves as the owner set it.
pub const LATCHED: &str =
    "Shift is latched on the keyboard, so G7 typed nothing: let it go and run G7 again";

/// Runs `clicks` with Shift free, refusing a Shift latched before; a Shift latched after is let go however `clicks`
/// ends.
pub fn around<K: Shift, T>(k: &K, clicks: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    if k.latched()? {
        return Err(LATCHED.into());
    }
    let mut free = Free { k, done: false };
    let got = clicks();
    match (got, free.now()) {
        (Ok(v), Ok(())) => Ok(v),
        (got, freed) => Err(super::joined(&[got.err(), freed.err()])),
    }
}

/// Lets go of a latched Shift once, at the latest when dropped, so a panic in the clicks still lets it go.
struct Free<'a, K: Shift> {
    k: &'a K,
    done: bool,
}

impl<K: Shift> Free<'_, K> {
    /// Lets go now.
    fn now(&mut self) -> Result<(), String> {
        self.done = true;
        let_go(self.k)
    }
}

impl<K: Shift> Drop for Free<'_, K> {
    fn drop(&mut self) {
        if !self.done {
            let _ = let_go(self.k);
        }
    }
}

/// Lets go of `k` when it is latched.
fn let_go<K: Shift>(k: &K) -> Result<(), String> {
    if k.latched()? { k.let_go() } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use super::*;

    /// A Shift latched or not, logging each let-go.
    #[derive(Default)]
    struct Fake {
        on: Cell<bool>,
        log: RefCell<Vec<&'static str>>,
    }

    impl Shift for Fake {
        fn latched(&self) -> Result<bool, String> {
            Ok(self.on.get())
        }

        fn let_go(&self) -> Result<(), String> {
            self.log.borrow_mut().push("let go");
            self.on.set(false);
            Ok(())
        }
    }

    #[test]
    fn a_shift_latched_before_refuses_the_run_and_stays_as_it_was() {
        let k = Fake::default();
        k.on.set(true);
        let e = around(&k, || -> Result<(), String> { panic!("typed") }).expect_err("refused");
        assert_eq!(e, LATCHED);
        assert!(k.on.get() && k.log.borrow().is_empty(), "never toggled");
    }

    #[test]
    fn a_shift_the_clicks_left_latched_goes_whether_they_end_well_or_fail() {
        let k = Fake::default();
        assert_eq!(around(&k, || Ok(1)), Ok(1));
        assert!(k.log.borrow().is_empty(), "nothing to let go");
        let e = around(&k, || -> Result<(), String> {
            k.on.set(true);
            Err("a click failed".into())
        });
        assert_eq!(e, Err("a click failed".into()));
        assert_eq!((k.on.get(), k.log.borrow().len()), (false, 1));
    }

    #[test]
    fn a_shift_left_latched_by_a_panic_inside_the_clicks_goes_too() {
        let k = Fake::default();
        let caught = catch_unwind(AssertUnwindSafe(|| {
            around(&k, || -> Result<(), String> {
                k.on.set(true);
                panic!("a gate bug")
            })
        }));
        assert!(caught.is_err(), "the panic goes on");
        assert_eq!((k.on.get(), k.log.borrow().len()), (false, 1));
    }
}
