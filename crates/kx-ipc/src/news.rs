//! The news job's frames (ADR-0111): the host asks which version the project's page names as the newest, and the job
//! answers that version's three numbers or one fixed fault. No text of the file ever crosses.

pub(crate) mod ask;
pub(crate) mod reply;
pub(crate) mod wire;

use crate::code::Code;

/// Why a look read no version; a fixed reason, never a server's or library's words.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NewsFault {
    /// A redirect named another host.
    Redirect = 1,
    /// The address or a redirect was not HTTPS.
    NotHttps = 2,
    /// No byte came for `stall_s`.
    Stall = 3,
    /// No connection: the name, the connection or TLS failed.
    Net = 4,
    /// The page answered with an error status, as for a missing file.
    Server = 5,
    /// The file is larger than the ask allows.
    TooBig = 6,
    /// The file names no version.
    BadFile = 7,
    /// The job failed inside.
    Internal = 8,
}

impl Code for NewsFault {
    const ALL: &'static [Self] = &[
        Self::Redirect,
        Self::NotHttps,
        Self::Stall,
        Self::Net,
        Self::Server,
        Self::TooBig,
        Self::BadFile,
        Self::Internal,
    ];

    fn code(self) -> u8 {
        self as u8
    }
}
