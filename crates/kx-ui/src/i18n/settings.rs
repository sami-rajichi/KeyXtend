//! The Settings window's worded parts (P13): a row's name, hint and choice names, a section's name, a value in its unit,
//! a range, and a note naming a row or a module. Digits stay Western, with the language's decimal and group marks.

use super::compose::{COUNT_VAR, FORM_VAR, FRACTION_FORM, form};
use super::keys::{
    SET_ASIDE, SET_CHORD_JOIN, SET_CHORD_LEAD, SET_CHORD_SAID, SET_DAYS, SET_GB, SET_HEADER,
    SET_HIGH_VAR, SET_HINT, SET_HOURS, SET_JOIN, SET_KEYS_VAR, SET_LEAD_VAR, SET_LINE, SET_LOW_VAR,
    SET_MARK_VAR, SET_MB, SET_MINUTES, SET_MODULE_VAR, SET_MS, SET_NEVER, SET_PERCENT, SET_PIXELS,
    SET_RANGE, SET_ROW, SET_ROW_VAR, SET_SECONDS, SET_SECTION, SET_SECTION_VAR, SET_TEXTS,
    SET_WAITS, SET_WAITS_OFF, SET_WORDS,
};
use super::{I18n, join};
use fluent_bundle::{FluentArgs, FluentValue};
use kx_module_api::MS_PER_S;
use kx_module_api::page::{Section, Unit};
use kx_module_api::ports::S_PER_MIN;
use serde::Serialize;
use toml::Value;

/// A value is read in thousandths, so a float keeps three decimals.
const MILLI: u128 = 1000;
/// Megabytes in a gigabyte, as binary sizes count.
const MB_PER_GB: u128 = 1024;
/// A factor's hundredths, as 1.25 reads 125 %.
const PERCENT: u128 = 100;
/// The decimals a value shows at most, trailing zeros dropped: seconds and the rest, a factor's percent, gigabytes.
const PLACES: u32 = 3;
const PERCENT_PLACES: u32 = 1;
const GB_PLACES: u32 = 2;

/// A value as its unit shows it.
#[derive(Clone, Debug, PartialEq)]
enum Shown {
    /// A 0 that means never.
    Never,
    /// A number with no unit.
    Bare(String),
    /// A number in the unit text `key`, with its plural form.
    In {
        key: &'static str,
        count: String,
        form: FluentValue<'static>,
    },
}

/// `name` as its serde name, as a section's or an act's id: `"look"`.
#[must_use]
pub fn spelled<T: Serialize>(name: T) -> String {
    let value = serde_json::to_value(name).ok();
    value
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The message of the row keyed `key` in `section`, as `set-keyboard-repeat-delay-ms`.
#[must_use]
pub fn row_key(section: Section, key: &str) -> String {
    let key = key.replace('_', SET_JOIN);
    format!("{SET_ROW}{}{SET_JOIN}{key}", spelled(section))
}

/// The message of the note under the row keyed `key` in `section`, as `set-look-mode.aside`.
#[must_use]
pub fn aside_key(section: Section, key: &str) -> String {
    format!("{}{SET_ASIDE}", row_key(section, key))
}

/// The line under choice `id`'s card on the row keyed `key` in `section`, as `set-look-theme.native-line`.
#[must_use]
pub fn line_key(section: Section, key: &str, id: &str) -> String {
    join(&row_key(section, key), &format!("{id}{SET_LINE}"))
}

impl I18n {
    /// The name of the row keyed `key` in `section`.
    #[must_use]
    pub fn set_name(&self, section: Section, key: &str) -> String {
        self.text(&row_key(section, key))
    }

    /// The hint of the row keyed `key` in `section`.
    #[must_use]
    pub fn set_hint(&self, section: Section, key: &str) -> String {
        self.text(&format!("{}{SET_HINT}", row_key(section, key)))
    }

    /// The note under the row keyed `key` in `section`, if it has one.
    #[must_use]
    pub fn set_aside(&self, section: Section, key: &str) -> Option<String> {
        self.find(&aside_key(section, key), None)
    }

    /// The line under choice `id`'s card on the row keyed `key` in `section`, if it has one.
    #[must_use]
    pub fn set_line(&self, section: Section, key: &str, id: &str) -> Option<String> {
        self.find(&line_key(section, key, id), None)
    }

    /// The name of choice or flag `id` on the row keyed `key` in `section`; `id` itself when it has none.
    #[must_use]
    pub fn set_choice(&self, section: Section, key: &str, id: &str) -> String {
        self.name_of(&row_key(section, key), id)
    }

    /// The name of choice `id` on the row keyed `key` in `section`, quoting `mark`, the value it stands for.
    #[must_use]
    pub fn set_mark(&self, section: Section, key: &str, id: &str, mark: &str) -> String {
        let mut args = FluentArgs::new();
        args.set(SET_MARK_VAR, mark.to_owned());
        let found = self.find(&join(&row_key(section, key), id), Some(&args));
        found.unwrap_or_else(|| id.to_owned())
    }

    /// The name of `section`.
    #[must_use]
    pub fn set_section(&self, section: Section) -> String {
        self.name_of(SET_SECTION, &spelled(section))
    }

    /// Text `key` naming row `row`, as a stepper's minus or a tie's note.
    #[must_use]
    pub fn set_about(&self, key: &str, row: &str) -> String {
        self.with(key, [(SET_ROW_VAR, row.to_owned())])
    }

    /// The window header's line, naming `section`, the section shown.
    #[must_use]
    pub fn set_header(&self, section: &str) -> String {
        self.with(SET_HEADER, [(SET_SECTION_VAR, section.to_owned())])
    }

    /// A feature's note that it waits for `module`, by its name.
    #[must_use]
    pub fn set_waits(&self, module: &str) -> String {
        self.with(SET_WAITS, [(SET_MODULE_VAR, module.to_owned())])
    }

    /// A feature's note that it waits for `module`, by its name, which the user switched off and should switch on.
    #[must_use]
    pub fn set_waits_off(&self, module: &str) -> String {
        self.with(SET_WAITS_OFF, [(SET_MODULE_VAR, module.to_owned())])
    }

    /// What readers hear of a shortcut example: its lead word, then `keys`, each name joined as readers hear it.
    #[must_use]
    pub fn set_chord(&self, keys: &[String]) -> String {
        let (lead, keys) = (
            self.text(SET_CHORD_LEAD),
            keys.join(&self.text(SET_CHORD_JOIN)),
        );
        self.with(SET_CHORD_SAID, [(SET_LEAD_VAR, lead), (SET_KEYS_VAR, keys)])
    }

    /// `value` in `unit`; with `never`, a 0 reads as Never.
    #[must_use]
    pub fn set_value(&self, unit: Unit, value: &Value, never: bool) -> String {
        self.worded(&self.shown(unit, value, never))
    }

    /// The range from `low` to `high` in `unit`: the low end bare when both ends read in the same unit.
    #[must_use]
    pub fn set_range(&self, unit: Unit, low: &Value, high: &Value, never: bool) -> String {
        let (low, high) = (self.shown(unit, low, never), self.shown(unit, high, never));
        let low = match (&low, &high) {
            (Shown::In { key, count, .. }, Shown::In { key: same, .. }) if key == same => {
                count.clone()
            }
            _ => self.worded(&low),
        };
        let high = self.worded(&high);
        self.with(SET_RANGE, [(SET_LOW_VAR, low), (SET_HIGH_VAR, high)])
    }

    /// `shown` in words.
    fn worded(&self, shown: &Shown) -> String {
        match shown {
            Shown::Never => self.text(SET_NEVER),
            Shown::Bare(n) => n.clone(),
            Shown::In { key, count, form } => {
                let mut args = FluentArgs::new();
                args.set(COUNT_VAR, count.clone());
                args.set(FORM_VAR, form.clone());
                self.format(key, Some(&args))
            }
        }
    }

    /// `value` as `unit` shows it, read in thousandths.
    fn shown(&self, unit: Unit, value: &Value, never: bool) -> Shown {
        let m = milli(value);
        if never && m == 0 {
            return Shown::Never;
        }
        let ms = u128::from(MS_PER_S);
        let per_min = u128::try_from(S_PER_MIN).unwrap_or(u128::MAX);
        let in_unit = |key, den, places| self.amount(key, m, den, places);
        match unit {
            Unit::Count => Shown::Bare(self.places(m, MILLI, PLACES, true)),
            Unit::Seconds => in_unit(SET_SECONDS, MILLI, PLACES),
            Unit::MsAsSeconds => in_unit(SET_SECONDS, MILLI * ms, PLACES),
            Unit::SecondsOrMinutes if m < MILLI * per_min || !m.is_multiple_of(MILLI * per_min) => {
                in_unit(SET_SECONDS, MILLI, PLACES)
            }
            Unit::SecondsOrMinutes => in_unit(SET_MINUTES, MILLI * per_min, PLACES),
            Unit::Minutes => in_unit(SET_MINUTES, MILLI, PLACES),
            Unit::Hours => in_unit(SET_HOURS, MILLI, PLACES),
            Unit::Days => in_unit(SET_DAYS, MILLI, PLACES),
            Unit::Ms => in_unit(SET_MS, MILLI, PLACES),
            Unit::Mb if m < MILLI * MB_PER_GB => in_unit(SET_MB, MILLI, PLACES),
            Unit::Mb => in_unit(SET_GB, MILLI * MB_PER_GB, GB_PLACES),
            Unit::Texts => in_unit(SET_TEXTS, MILLI, PLACES),
            Unit::Words => in_unit(SET_WORDS, MILLI, PLACES),
            Unit::Percent => in_unit(SET_PERCENT, MILLI, PLACES),
            Unit::FactorAsPercent => in_unit(SET_PERCENT, MILLI / PERCENT, PERCENT_PLACES),
            Unit::Pixels => in_unit(SET_PIXELS, MILLI, PLACES),
        }
    }

    /// `num` / `den` in unit text `key`: its number, and the plural form a whole one takes; a fraction takes CLDR's.
    fn amount(&self, key: &'static str, num: u128, den: u128, places: u32) -> Shown {
        let count = self.places(num, den, places, true);
        let whole = den != 0 && num.is_multiple_of(den);
        let form = match usize::try_from(num.checked_div(den).unwrap_or_default()) {
            Ok(n) if whole => form(n),
            _ => FluentValue::from(FRACTION_FORM),
        };
        Shown::In { key, count, form }
    }
}

/// `value` in thousandths, rounded; a value below 0 or not a number reads as 0.
fn milli(value: &Value) -> u128 {
    match value {
        Value::Integer(i) => u128::try_from(*i).unwrap_or_default().saturating_mul(MILLI),
        Value::Float(f) => float_milli(*f),
        _ => 0,
    }
}

/// `x` in thousandths, rounded; NaN and values below 0 read as 0.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a setting's float is small and checked; NaN and negatives are clamped to 0 first, the top saturates"
)]
fn float_milli(x: f64) -> u128 {
    let scaled = (x * MILLI as f64).round();
    if scaled.is_nan() || scaled <= 0.0 {
        0
    } else {
        scaled as u128
    }
}
