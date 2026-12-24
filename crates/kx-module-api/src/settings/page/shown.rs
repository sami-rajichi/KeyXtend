//! How a number reads: its digits with a language's marks, and a setting's value as its unit shows it, for the Settings
//! window and for whatever quotes it.

use super::Unit;
use crate::MS_PER_S;
use crate::ports::S_PER_MIN;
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
/// The base decimals count in, and the digits of a group.
const TEN: u128 = 10;
const GROUP: usize = 3;

/// A number's digits, before a language's marks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digits {
    whole: u128,
    /// The digits after the decimal mark; empty when it shows none.
    part: String,
}

impl Digits {
    /// `num` / `den` rounded to `places` decimals; `trim` drops the zeros that end them. By 0 it is 0.
    #[must_use]
    pub fn of(num: u128, den: u128, places: u32, trim: bool) -> Self {
        let scale = TEN.pow(places);
        let scaled = Self::round(num.saturating_mul(scale), den);
        let width = usize::try_from(places).unwrap_or_default();
        let part = match scaled % scale {
            _ if width == 0 => String::new(),
            part => format!("{part:0width$}"),
        };
        let kept = if trim {
            part.trim_end_matches('0')
        } else {
            &part
        };
        Self {
            whole: scaled / scale,
            part: kept.to_owned(),
        }
    }

    /// `num` / `den` to the nearest whole number, half up; by 0 it is 0.
    #[must_use]
    pub fn round(num: u128, den: u128) -> u128 {
        num.saturating_add(den / 2)
            .checked_div(den)
            .unwrap_or_default()
    }

    /// The whole number `whole`.
    #[must_use]
    pub const fn whole(whole: u128) -> Self {
        Self {
            whole,
            part: String::new(),
        }
    }

    /// The number with the mark `group` between its thousands and `decimal` before its decimals.
    #[must_use]
    pub fn text(&self, decimal: &str, group: &str) -> String {
        let digits = self.whole.to_string();
        let mut out = String::new();
        for (at, digit) in digits.chars().enumerate() {
            if at > 0 && (digits.len() - at).is_multiple_of(GROUP) {
                out.push_str(group);
            }
            out.push(digit);
        }
        if !self.part.is_empty() {
            out.push_str(decimal);
            out.push_str(&self.part);
        }
        out
    }
}

/// A setting's number as its unit shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The unit's name among the texts of units, as `seconds`; `None` for a bare count.
    pub unit: Option<&'static str>,
    /// Its digits.
    pub digits: Digits,
    /// The whole number its plural form is chosen by; `None` for a fraction, also one whose digits round to a whole.
    pub plural: Option<u128>,
}

impl Unit {
    /// `milli` thousandths as this unit shows them.
    #[must_use]
    pub fn shown(self, milli: u128) -> Shown {
        let (unit, den, places) = self.scale(milli);
        Shown {
            unit,
            digits: Digits::of(milli, den, places, true),
            plural: milli.is_multiple_of(den).then_some(milli / den),
        }
    }

    /// The name of the unit `milli` thousandths read in, how many of them make one of it, and its decimals at most.
    fn scale(self, milli: u128) -> (Option<&'static str>, u128, u32) {
        let per_min = MILLI * u128::from(S_PER_MIN.unsigned_abs());
        let name = match self {
            Self::Count => return (None, MILLI, PLACES),
            Self::MsAsSeconds => return (Some("seconds"), MILLI * u128::from(MS_PER_S), PLACES),
            Self::SecondsOrMinutes if milli >= per_min && milli.is_multiple_of(per_min) => {
                return (Some("minutes"), per_min, PLACES);
            }
            Self::Mb if milli >= MILLI * MB_PER_GB => {
                return (Some("gb"), MILLI * MB_PER_GB, GB_PLACES);
            }
            Self::FactorAsPercent => return (Some("percent"), MILLI / PERCENT, PERCENT_PLACES),
            Self::Seconds | Self::SecondsOrMinutes => "seconds",
            Self::Minutes => "minutes",
            Self::Hours => "hours",
            Self::Days => "days",
            Self::Ms => "ms",
            Self::Mb => "mb",
            Self::Texts => "texts",
            Self::Words => "words",
            Self::Percent => "percent",
            Self::Pixels => "pixels",
        };
        (Some(name), MILLI, PLACES)
    }
}

/// `value` in thousandths, rounded; `None` for one below 0 or no number.
#[must_use]
pub fn milli(value: &Value) -> Option<u128> {
    match value {
        Value::Integer(i) => Some(u128::try_from(*i).ok()?.saturating_mul(MILLI)),
        Value::Float(f) => float_milli(*f),
        _ => None,
    }
}

/// `x` in thousandths, rounded; `None` for NaN and values below 0.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a setting's float is small and checked; NaN and negatives are left out first, the top saturates"
)]
fn float_milli(x: f64) -> Option<u128> {
    (x >= 0.0).then(|| (x * MILLI as f64).round() as u128)
}
