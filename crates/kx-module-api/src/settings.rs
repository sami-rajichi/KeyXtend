//! A module's settings contract: section version, defaults, migrations, validator, the page Settings shows and the
//! lists its sourced rows offer.

mod offers;
pub mod page;

pub use offers::{Offer, Offered, Offers};

use crate::SettingsError;
use page::Page;
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Display;
use std::ops::RangeInclusive;

/// A module's settings type: read and written with serde (the Settings window writes values back),
/// plus rules serde cannot express.
///
/// Mark the type `#[serde(deny_unknown_fields)]`, or a misspelt key passes silently.
pub trait Settings: Serialize + DeserializeOwned {
    /// Checks rules such as ranges; the default accepts everything.
    ///
    /// # Errors
    /// `SettingsError::Invalid` when a rule is broken.
    fn check(&self) -> Result<(), SettingsError> {
        Ok(())
    }
}

/// Upgrades a settings section by one version, in place; it sees the values without the `version` key.
pub type Migration = fn(&mut toml::Table) -> Result<(), SettingsError>;

/// How the kernel reads, upgrades and checks one module's settings section.
/// Sections are flat: a nested table is compared and reset as one value.
#[derive(Debug)]
pub struct SettingsSpec {
    /// The current section version, starting at 1.
    pub version: u32,
    /// The module's embedded `defaults.toml` text: every setting, optional ones too, and no `version` key.
    /// `validate` must refuse keys not in it, which repair then resets.
    pub defaults: &'static str,
    /// Entry `i` upgrades version `i + 1` to `i + 2`.
    pub migrations: &'static [Migration],
    /// Checks a whole section, usually `validate_as::<T>`.
    pub validate: fn(&toml::Table) -> Result<(), SettingsError>,
    /// The owner's embedded `settings-page.toml` text, its rows in Settings; `""` when it has none.
    pub page: &'static str,
    /// The section re-reads itself on `SettingsChanged`, so a write needs no restart (ADR-0063).
    pub live: bool,
    /// The lists its sourced rows and sub-pages offer, as translate sites or languages; `None` offers none.
    pub offers: Option<Offers>,
}

impl SettingsSpec {
    /// True when there is one migration per version step, `version - 1` in all.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        let steps = self
            .version
            .checked_sub(1)
            .and_then(|n| usize::try_from(n).ok());
        steps == Some(self.migrations.len())
    }

    /// The embedded defaults read as `T` and checked.
    ///
    /// # Errors
    /// `SettingsError::Parse` when the defaults do not parse, or the error from `check`.
    pub fn defaults_as<T: Settings>(&self) -> Result<T, SettingsError> {
        let table: toml::Table = self
            .defaults
            .parse()
            .map_err(|e: toml::de::Error| SettingsError::Parse(e.to_string()))?;
        parse_as(&table)
    }

    /// The embedded page, parsed; `None` when the owner has none.
    ///
    /// # Errors
    /// `SettingsError::Parse` when the page does not parse.
    pub fn page(&self) -> Result<Option<Page>, SettingsError> {
        if self.page.is_empty() {
            return Ok(None);
        }
        Page::parse(self.page).map(Some)
    }
}

/// Checks `table` by reading it as `T` and running `T::check`.
///
/// # Errors
/// `SettingsError::Parse` when it does not fit `T`, or the error from `check`.
pub fn validate_as<T: Settings>(table: &toml::Table) -> Result<(), SettingsError> {
    parse_as::<T>(table).map(drop)
}

/// Reads `table` as `T` and runs `T::check`.
///
/// # Errors
/// `SettingsError::Parse` when it does not fit `T`, or the error from `check`.
pub fn parse_as<T: Settings>(table: &toml::Table) -> Result<T, SettingsError> {
    let value = T::deserialize(table.clone()).map_err(|e| SettingsError::Parse(e.to_string()))?;
    value.check()?;
    Ok(value)
}

/// Refuses `value` of setting `key` outside `range`, naming the range; NaN is outside every range.
///
/// # Errors
/// `SettingsError::Invalid` when `value` is outside `range`.
pub fn within<T: Copy + PartialOrd + Display>(
    key: &str,
    value: T,
    range: &RangeInclusive<T>,
) -> Result<(), SettingsError> {
    if range.contains(&value) {
        return Ok(());
    }
    let (lo, hi) = (range.start(), range.end());
    Err(SettingsError::Invalid(format!(
        "{key} must be from {lo} to {hi}"
    )))
}

/// Refuses a broken pair of settings with `why`, which names both keys.
///
/// # Errors
/// `SettingsError::Invalid` with `why` when `bad`.
pub fn refuse_if(bad: bool, why: &str) -> Result<(), SettingsError> {
    if bad {
        Err(SettingsError::Invalid(why.to_owned()))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    const MAX_SPEED: u32 = 10;

    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Demo {
        speed: u32,
    }

    impl Settings for Demo {
        fn check(&self) -> Result<(), SettingsError> {
            if self.speed > MAX_SPEED {
                return Err(SettingsError::Invalid("speed is too high".into()));
            }
            Ok(())
        }
    }

    #[derive(Serialize, Deserialize)]
    struct Plain {
        speed: u32,
    }

    impl Settings for Plain {}

    fn table(text: &str) -> toml::Table {
        text.parse().unwrap()
    }

    #[allow(clippy::unnecessary_wraps, reason = "matches the Migration signature")]
    fn step(_: &mut toml::Table) -> Result<(), SettingsError> {
        Ok(())
    }

    fn spec(version: u32, migrations: &'static [Migration]) -> SettingsSpec {
        SettingsSpec {
            version,
            defaults: "speed = 3",
            migrations,
            validate: validate_as::<Demo>,
            page: "",
            live: false,
            offers: None,
        }
    }

    #[test]
    fn one_migration_per_step_is_consistent() {
        assert!(spec(1, &[]).is_consistent());
        assert!(spec(3, &[step, step]).is_consistent());
    }

    #[test]
    fn a_missing_or_extra_migration_is_inconsistent() {
        assert!(!spec(2, &[]).is_consistent());
        assert!(!spec(1, &[step]).is_consistent());
    }

    #[test]
    fn version_zero_is_inconsistent() {
        assert!(!spec(0, &[]).is_consistent());
    }

    #[test]
    fn an_unknown_key_fails_to_parse() {
        let bad = table("speed = 3\nextra = 1");
        assert!(matches!(
            validate_as::<Demo>(&bad),
            Err(SettingsError::Parse(_))
        ));
        assert!(matches!(
            parse_as::<Demo>(&bad),
            Err(SettingsError::Parse(_))
        ));
    }

    #[test]
    fn a_failing_check_is_invalid() {
        let fast = table(&format!("speed = {}", MAX_SPEED + 1));
        assert!(matches!(
            validate_as::<Demo>(&fast),
            Err(SettingsError::Invalid(_))
        ));
        assert!(matches!(
            parse_as::<Demo>(&fast),
            Err(SettingsError::Invalid(_))
        ));
    }

    #[test]
    fn a_good_table_parses() {
        let good = table("speed = 3");
        assert_eq!(validate_as::<Demo>(&good), Ok(()));
        assert_eq!(parse_as::<Demo>(&good).map(|d| d.speed), Ok(3));
    }

    #[test]
    fn the_default_check_accepts() {
        assert_eq!(
            parse_as::<Plain>(&table("speed = 99")).map(|p| p.speed),
            Ok(99)
        );
    }

    #[test]
    fn within_takes_both_ends_and_names_the_range_when_out() {
        assert_eq!(within("speed", 1, &(1..=MAX_SPEED)), Ok(()));
        assert_eq!(within("speed", MAX_SPEED, &(1..=MAX_SPEED)), Ok(()));
        let why = "speed must be from 1 to 10".to_owned();
        assert_eq!(
            within("speed", 0, &(1..=MAX_SPEED)),
            Err(SettingsError::Invalid(why))
        );
        assert!(within("ratio", f32::NAN, &(0.0..=1.0)).is_err(), "NaN");
    }

    #[test]
    fn refuse_if_names_the_broken_pair_only_when_it_is_broken() {
        let why = "poll_ms must not pass open_ms";
        assert_eq!(refuse_if(false, why), Ok(()));
        assert_eq!(
            refuse_if(true, why),
            Err(SettingsError::Invalid(why.to_owned()))
        );
    }

    #[test]
    fn the_spec_validates_its_defaults() {
        let spec = spec(1, &[]);
        assert_eq!((spec.validate)(&table(spec.defaults)), Ok(()));
    }

    #[test]
    fn the_defaults_read_as_the_settings_type() {
        let speed = spec(1, &[]).defaults_as::<Demo>().map(|d| d.speed);
        assert_eq!(speed, Ok(3));
        let broken = SettingsSpec {
            defaults: "speed = [",
            ..spec(1, &[])
        };
        let err = broken.defaults_as::<Demo>().err();
        assert!(matches!(err, Some(SettingsError::Parse(_))), "{err:?}");
        let fast = SettingsSpec {
            defaults: "speed = 99",
            ..spec(1, &[])
        };
        let err = fast.defaults_as::<Demo>().err();
        assert!(matches!(err, Some(SettingsError::Invalid(_))), "{err:?}");
    }
}
