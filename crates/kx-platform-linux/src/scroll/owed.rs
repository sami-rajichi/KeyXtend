//! The lines a run still owes the wheel, which turns whole notches only.

use super::Wheel;
use kx_module_api::ports::Dir;

/// The lines owed one way, under one notch after each turn.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(super) struct Owed {
    dir: Option<Dir>,
    lines: f64,
}

impl Owed {
    /// Adds `lines` towards `dir` and takes out the whole notches now due, `most` at most; another way starts afresh,
    /// and what a capped turn leaves over is dropped.
    pub(super) fn take(&mut self, dir: Dir, lines: f64, wheel: Wheel) -> u32 {
        if self.dir != Some(dir) {
            *self = Self {
                dir: Some(dir),
                lines: 0.0,
            };
        }
        self.lines += lines;
        let mut notches = 0;
        while self.lines >= wheel.lines && notches < wheel.most {
            self.lines -= wheel.lines;
            notches += 1;
        }
        if self.lines >= wheel.lines {
            self.lines = 0.0;
        }
        notches
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const WHEEL: Wheel = Wheel {
        lines: 3.0,
        most: 4,
        back_px: 0,
    };

    #[test]
    fn lines_add_up_to_whole_notches() {
        let mut owed = Owed::default();
        let turns = [1.0, 1.0, 1.0, 2.5, 0.5].map(|l| owed.take(Dir::Down, l, WHEEL));
        assert_eq!(turns, [0, 0, 1, 0, 1]);
    }

    #[test]
    fn another_way_starts_afresh() {
        let mut owed = Owed::default();
        assert_eq!(owed.take(Dir::Down, 2.9, WHEEL), 0);
        assert_eq!(owed.take(Dir::Up, 0.2, WHEEL), 0, "the 2.9 down are gone");
        assert_eq!(owed.take(Dir::Up, 2.8, WHEEL), 1);
    }

    #[test]
    fn a_huge_turn_is_capped_and_leaves_nothing_piled_up() {
        let mut owed = Owed::default();
        assert_eq!(owed.take(Dir::Right, 1e9, WHEEL), WHEEL.most);
        assert_eq!(owed.take(Dir::Right, 0.0, WHEEL), 0);
    }

    proptest! {
        #[test]
        fn small_steps_turn_what_they_add_up_to(steps in prop::collection::vec(0.0..3.0_f64, 0..60)) {
            let mut owed = Owed::default();
            let turned: u32 = steps.iter().map(|&s| owed.take(Dir::Down, s, WHEEL)).sum();
            let sum: f64 = steps.iter().sum();
            let left = sum - f64::from(turned) * WHEEL.lines;
            prop_assert!((-1e-6..WHEEL.lines + 1e-6).contains(&left), "{left}");
        }
    }
}
