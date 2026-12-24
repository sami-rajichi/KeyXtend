//! The new-version look's port (ADR-0111): one read of one small file at a fixed address, which gives the newest
//! version's three numbers and nothing else. Only `Network` reaches it, and it sends nothing about the person.

use super::HttpsUrl;
use crate::{Capability, Event, ServiceId, ServiceKey};
use kx_ipc::{MS_PER_S, NET_TRY_WAITS, NEWS_BYTES, NewsFault, STALL_S};
use std::ops::RangeInclusive;
use thiserror::Error;

/// A program's version of three plain numbers, which the frames carry.
pub use kx_ipc::AppVersion;

/// One look at the file that names the newest version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewsAsk {
    /// The file's address; only its own host may answer.
    pub address: HttpsUrl,
    /// The most bytes the file may hold, within `MAX_BYTES`.
    pub max_bytes: u32,
    /// Seconds without a byte before the look stops, within `WAIT_S`.
    pub wait_s: u16,
    /// The most memory the look's job may take, in MB, within `JOB_MB`.
    pub job_mb: u32,
}

impl NewsAsk {
    /// The range of `max_bytes`, the frames' own.
    pub const MAX_BYTES: RangeInclusive<u32> = NEWS_BYTES;
    /// The range of `wait_s`, the frames' own.
    pub const WAIT_S: RangeInclusive<u16> = STALL_S;
    /// The range of `job_mb`: room for the job's program and TLS, up to a small PC's share.
    pub const JOB_MB: RangeInclusive<u32> = 32..=1024;

    /// Refuses a value outside its range, before any job starts.
    ///
    /// # Errors
    /// `Range` naming the first one.
    pub fn check(&self) -> Result<(), NewsError> {
        let bad = first_bad!(self, max_bytes: Self::MAX_BYTES, wait_s: Self::WAIT_S, job_mb: Self::JOB_MB);
        bad.map_or(Ok(()), |name| Err(NewsError::Range(name)))
    }

    /// The longest the look lasts, in ms: its waits for a connection, the answer and the file, so a page that drips
    /// bytes still ends.
    #[must_use]
    pub fn deadline_ms(&self) -> u32 {
        let wait_ms = u32::from(self.wait_s).saturating_mul(MS_PER_S);
        wait_ms.saturating_mul(NET_TRY_WAITS)
    }
}

/// Why a look read no version; a fixed reason, never a server's words.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum NewsError {
    /// The ask's value of this name is outside its range.
    #[error("the look's {0} is outside its range")]
    Range(&'static str),
    /// The page sent the look to another host or to a plain address.
    #[error("the page sent the look elsewhere")]
    Host,
    /// No byte came in time.
    #[error("the page did not answer in time")]
    Late,
    /// No connection, as offline.
    #[error("there is no connection")]
    Net,
    /// The page answered with an error, as for a missing file.
    #[error("the page answered with an error")]
    Server,
    /// The file is larger than the look allows.
    #[error("the file is too large")]
    TooBig,
    /// The file names no version.
    #[error("the file names no version")]
    BadFile,
    /// The news job failed inside.
    #[error("the news job failed")]
    Internal,
    /// The news job did not start, or ended without an answer.
    #[error("the news job ended")]
    Gone,
}

/// Each fault the `news` job sends, as the error the module logs.
impl From<NewsFault> for NewsError {
    fn from(fault: NewsFault) -> Self {
        match fault {
            NewsFault::Redirect | NewsFault::NotHttps => Self::Host,
            NewsFault::Stall => Self::Late,
            NewsFault::Net => Self::Net,
            NewsFault::Server => Self::Server,
            NewsFault::TooBig => Self::TooBig,
            NewsFault::BadFile => Self::BadFile,
            NewsFault::Internal => Self::Internal,
        }
    }
}

/// Reads which version is the newest; the platform provides it.
pub trait News: Send + Sync {
    /// The version the file at `ask.address` names. It waits for the network, so call it off the module's thread.
    ///
    /// # Errors
    /// `Range` when `ask.check` refuses it, else why no version was read.
    fn look(&self, ask: &NewsAsk) -> Result<AppVersion, NewsError>;
}

/// From Settings: the news module looks now and says what it found.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LookNow;

impl Event for LookNow {
    const NAME: &'static str = "look-now";
}

/// From the news module: whether a look the user asked for runs, sent as it begins, as it is answered and at the
/// module's stop, so its row in Settings can say so.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Looking {
    /// The look runs.
    pub on: bool,
}

impl Event for Looking {
    const NAME: &'static str = "looking";
}

/// The new-version service; it needs `Network`.
pub struct NewsKey;

impl ServiceKey for NewsKey {
    type Api = dyn News;
    const ID: ServiceId = ServiceId::new("news");
    const CAPABILITY: Option<Capability> = Some(Capability::Network);
}

#[cfg(test)]
mod tests;
