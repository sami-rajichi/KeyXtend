//! The filming itself: before every copy it asks whether only our own windows lie in the box, and once more after the
//! last. The steps run beside it and read from `Shared` whether the box is at rest.

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::{Copy, Film};
use crate::shots::moment::Miss;

/// What a look at the screen brought home.
#[derive(Debug)]
pub enum Seen {
    /// A picture of the box.
    New(Copy),
    /// The screen showed nothing new up to this time, in µs of Windows' own counter.
    Nothing(i64),
}

/// What copies the box from the screen.
pub trait Eye {
    /// The next picture of the box, waited for up to `wait_ms`. After an error this eye is blind, and another may see.
    fn next(&mut self, wait_ms: u64) -> Result<Seen, String>;
    /// How it copies, for the report.
    fn way(&self) -> String;
}

/// What the filming and the steps share.
pub struct Shared {
    film: Mutex<Film>,
    changed_us: AtomicI64,
    stop: AtomicBool,
    fault: Mutex<Option<Miss>>,
    way: Mutex<String>,
}

/// Locks `m`; a panic elsewhere never blocks the clean-up.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    /// Shares the empty `film`.
    pub fn new(film: Film) -> Self {
        Self {
            film: Mutex::new(film),
            changed_us: AtomicI64::new(i64::MAX),
            stop: AtomicBool::new(false),
            fault: Mutex::new(None),
            way: Mutex::new(String::new()),
        }
    }

    /// Asks the filming to end.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
    }

    /// Fails with why the filming stopped by itself, if it did.
    pub fn check(&self) -> Result<(), Miss> {
        lock(&self.fault).clone().map_or(Ok(()), Err)
    }

    /// The box has not changed for `rest_ms` at `now_us`; false before the first picture.
    pub fn quiet(&self, now_us: i64, rest_ms: u64) -> bool {
        let since = now_us.saturating_sub(self.changed_us.load(Ordering::Acquire));
        since
            >= i64::try_from(rest_ms)
                .unwrap_or(i64::MAX)
                .saturating_mul(1000)
    }

    /// The first picture has come.
    pub fn began(&self) -> bool {
        self.changed_us.load(Ordering::Acquire) != i64::MAX
    }

    /// The numbers of the filming for the report, as `Looks::told` gives them, and how the pictures were copied.
    pub fn told(&self, gap_ms: u64, whole: bool) -> Value {
        let film = lock(&self.film);
        let mut told = film.looks().told(gap_ms, whole);
        told["pictures"] = json!(film.count());
        told["copied_by"] = json!(*lock(&self.way));
        told
    }

    /// The film once the filming ended, or why it does not count.
    pub fn take(&self) -> Result<Film, Miss> {
        self.check()?;
        let film = lock(&self.film);
        if film.count() == 0 {
            return Err(Miss::hole("the screen gave no picture of the box"));
        }
        Ok(film.clone())
    }

    /// Notes `why` as the first fault.
    fn fail(&self, why: Miss) {
        lock(&self.fault).get_or_insert(why);
    }
}

/// Films with `eye` until `shared` says stop, asking `clear` before each copy and after the last; a fault ends it and
/// waits in `shared`.
pub fn roll(
    eye: &mut dyn Eye,
    clear: &dyn Fn() -> Result<(), Miss>,
    shared: &Shared,
    wait_ms: u64,
) {
    *lock(&shared.way) = eye.way();
    let step = |eye: &mut dyn Eye| -> Result<(), Miss> {
        clear()?;
        match eye.next(wait_ms).map_err(Miss::hole)? {
            Seen::New(copy) => {
                let at_us = copy.at_us;
                if lock(&shared.film).add(copy).map_err(Miss::end)? {
                    shared.changed_us.store(at_us, Ordering::Release);
                }
            }
            Seen::Nothing(at_us) => lock(&shared.film).rest(at_us),
        }
        Ok(())
    };
    while !shared.stop.load(Ordering::Acquire) {
        if let Err(why) = step(eye) {
            shared.fail(why);
            return;
        }
    }
    if let Err(why) = clear() {
        shared.fail(why);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::tests::{BOX, copy};
    use super::*;

    /// An eye that shows `copies` one by one, then asks for the end.
    struct Script<'a> {
        copies: Vec<Copy>,
        shared: &'a Shared,
    }

    impl Eye for Script<'_> {
        fn next(&mut self, _: u64) -> Result<Seen, String> {
            if self.copies.is_empty() {
                self.shared.stop();
                return Ok(Seen::Nothing(900));
            }
            Ok(Seen::New(self.copies.remove(0)))
        }

        fn way(&self) -> String {
            "script".into()
        }
    }

    /// Films two changing copies while the `bad`th look at the windows finds a foreign one; how often it looked.
    fn filmed(bad: Option<usize>) -> (Shared, usize) {
        let shared = Shared::new(Film::new(BOX, 1));
        let looks = Cell::new(0);
        let clear = || {
            looks.set(looks.get() + 1);
            if bad == Some(looks.get()) {
                Err(Miss::end("[Other] of other.exe lies in the box"))
            } else {
                Ok(())
            }
        };
        let copies = vec![copy(100, 1, &[(0, 0)]), copy(200, 2, &[(0, 0)])];
        let mut eye = Script {
            copies,
            shared: &shared,
        };
        roll(&mut eye, &clear, &shared, 5);
        (shared, looks.get())
    }

    #[test]
    fn it_looks_before_every_copy_and_once_after_the_last() {
        let (shared, looks) = filmed(None);
        assert_eq!(looks, 4, "two copies, one look for more, one at the end");
        assert_eq!(shared.take().expect("a film").count(), 2);
        let told = shared.told(40, false);
        assert_eq!(
            (&told["copied_by"], &told["copies"]),
            (&json!("script"), &json!(2))
        );
    }

    #[test]
    fn a_foreign_window_ends_the_film_and_none_of_it_counts() {
        for bad in 1..=4 {
            let (shared, looks) = filmed(Some(bad));
            assert_eq!(looks, bad, "it stops at once");
            let why = shared.take().expect_err("no film");
            assert!(why.why.contains("other.exe") && !why.again, "{why:?}");
        }
    }

    /// An eye that is blind from the start.
    struct Blind;

    impl Eye for Blind {
        fn next(&mut self, _: u64) -> Result<Seen, String> {
            Err("Windows stopped handing over the screen".into())
        }

        fn way(&self) -> String {
            "blind".into()
        }
    }

    #[test]
    fn a_screen_that_is_no_longer_handed_over_is_worth_another_try() {
        let shared = Shared::new(Film::new(BOX, 1));
        roll(&mut Blind, &|| Ok(()), &shared, 5);
        let miss = shared.take().expect_err("no film");
        assert!(miss.again && miss.why.contains("stopped"), "{miss:?}");
        assert_eq!(shared.told(40, true)["copied_by"], json!("blind"));
    }

    #[test]
    fn the_box_is_quiet_once_nothing_changed_for_long_enough() {
        let empty = Shared::new(Film::new(BOX, 1));
        assert!(
            !empty.began() && !empty.quiet(i64::MAX / 2, 1),
            "nothing was seen yet"
        );
        assert!(empty.take().is_err());
        let (shared, _) = filmed(None);
        assert!(!shared.quiet(200 + 399_999, 400) && shared.quiet(200 + 400_000, 400));
    }
}
