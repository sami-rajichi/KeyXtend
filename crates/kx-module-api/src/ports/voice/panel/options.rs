//! The Options page: switches, steppers and choices, each with the facts its value, its unit and dimmed ends need. The
//! units and ends are Settings' own, under their old names here.

use crate::ports::Hundredths;
pub use crate::settings::page::{Ends, Unit as OptionUnit};

/// An option's value and how it changes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum OptionValue {
    /// A switch, on or off.
    Switch(bool),
    /// A whole number with minus and plus.
    Number {
        /// The value, in its unit.
        value: u32,
        /// What 0 stands for now, as `threads`' real cores in Auto (8), and 0 until they are read; `None` when 0 is
        /// just 0.
        auto: Option<u32>,
        /// How it reads.
        unit: OptionUnit,
        /// Where it stands.
        ends: Ends,
    },
    /// A factor with minus and plus, such as `card_gain`'s 1.5×.
    Factor {
        /// The value.
        value: Hundredths,
        /// Where it stands.
        ends: Ends,
    },
    /// One of a few names, such as `place`'s, with chevrons to the one before or after.
    Choice {
        /// The value's name in the setting, which also names its text.
        name: &'static str,
        /// Where it stands.
        ends: Ends,
    },
    /// One of two names, such as `insert`'s, as two chips with the chosen one checked; minus picks the first.
    Pair {
        /// The two names in the setting, in order, which also name their chips' texts.
        names: [&'static str; 2],
        /// The second is chosen.
        second: bool,
    },
    /// The line under a pair whose second name is chosen, saying what that choice does; the row's key names its text.
    Hint,
}

/// One row of the Options page.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct OptionRow {
    /// The setting's key, which also names its text.
    pub key: &'static str,
    /// Its value.
    pub value: OptionValue,
    /// It acts now; a stepper whose switch is off shows dimmed.
    pub live: bool,
}
