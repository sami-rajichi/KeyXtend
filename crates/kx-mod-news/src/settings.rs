//! The `[news]` settings (ADR-0111): whether to look, how often, a look's limits, and when the last one read the page.

use std::ops::RangeInclusive;
use std::time::Duration;

use kx_module_api::ports::{HOURS_PER_DAY, NewsAsk};
use kx_module_api::{Settings, SettingsError, SettingsSpec, validate_as, within};
use serde::{Deserialize, Serialize};

use crate::plan::NEVER;
use crate::table::Table;

/// Days between two looks.
pub const EVERY_DAYS: RangeInclusive<u16> = 1..=90;
/// Hours before a look that failed is tried again.
pub const RETRY_H: RangeInclusive<u16> = 1..=168;
/// Seconds of the longest single wait.
pub const CHECK_S: RangeInclusive<u16> = 60..=14_400;
/// Seconds since 1970 of the last look.
pub const LOOKED_AT: RangeInclusive<i64> = NEVER..=i64::MAX;
/// The key the module sets when the question is answered.
pub const LOOK_KEY: &str = "look";
/// The words that key holds after a yes and a no, as `Look` spells them.
pub const LOOK_ON: &str = "on";
pub const LOOK_OFF: &str = "off";
/// The key the module sets itself after each look that read the page.
pub const LOOKED_AT_KEY: &str = "looked_at";

/// How the kernel reads the `[news]` section: version 1, with the defaults embedded.
pub static SPEC: SettingsSpec = SettingsSpec {
    version: 1,
    defaults: include_str!("../defaults.toml"),
    migrations: &[],
    validate: validate_as::<NewsSettings>,
    page: include_str!("../settings-page.toml"),
    live: false,
    offers: None,
};

/// Whether the app looks for new versions.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    /// Not answered yet: each start asks, and nothing is read.
    Ask,
    /// The user said yes.
    On,
    /// The user said no.
    Off,
}

/// The module's settings; every value comes from `defaults.toml` or the user's file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewsSettings {
    /// Whether to look.
    pub look: Look,
    /// Days between two looks.
    pub every_days: u16,
    /// Hours before a look that failed is tried again.
    pub retry_h: u16,
    /// Seconds of the longest single wait, after which both clocks are read again.
    pub check_s: u16,
    /// Seconds without a byte before a look stops.
    pub wait_s: u16,
    /// The most memory a look's job may take, in MB.
    pub job_mb: u32,
    /// When the last look read the page, in seconds since 1970; 0 is never.
    pub looked_at: i64,
}

impl NewsSettings {
    /// The wait between two looks.
    #[must_use]
    pub fn every(&self) -> Duration {
        Duration::from_hours(HOURS_PER_DAY.unsigned_abs() * u64::from(self.every_days))
    }

    /// The wait after a look that failed.
    #[must_use]
    pub fn retry(&self) -> Duration {
        Duration::from_hours(u64::from(self.retry_h))
    }

    /// The longest single wait before both clocks are read again.
    #[must_use]
    pub fn check_every(&self) -> Duration {
        Duration::from_secs(self.check_s.into())
    }

    /// What one look asks of `table`'s address.
    #[must_use]
    pub(crate) fn ask(&self, table: &Table) -> NewsAsk {
        NewsAsk {
            address: table.address.clone(),
            max_bytes: table.max_bytes,
            wait_s: self.wait_s,
            job_mb: self.job_mb,
        }
    }
}

impl Settings for NewsSettings {
    fn check(&self) -> Result<(), SettingsError> {
        within("every_days", self.every_days, &EVERY_DAYS)?;
        within("retry_h", self.retry_h, &RETRY_H)?;
        within("check_s", self.check_s, &CHECK_S)?;
        within("wait_s", self.wait_s, &NewsAsk::WAIT_S)?;
        within("job_mb", self.job_mb, &NewsAsk::JOB_MB)?;
        within(LOOKED_AT_KEY, self.looked_at, &LOOKED_AT)
    }
}

#[cfg(test)]
mod tests;
