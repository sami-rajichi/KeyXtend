//! What the news job answers: the newest version's numbers, or one fixed fault.

use super::NewsFault;
use super::wire::VERSION_LEN;
use crate::AppVersion;
use crate::code::{Code, Kind};
use crate::error::IpcError;
use crate::frame::{Head, write_head};
use crate::limits::FAILED_LEN;
use crate::wire::{Payload, Put, Sink};
use std::io::{Read, Write};

/// A message from the news job to the host, answering one look.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NewsReply {
    /// The version the file names.
    Newest {
        /// The look this answers.
        id: u32,
        /// Its three numbers.
        version: AppVersion,
    },
    /// No version was read, for a fixed reason.
    Failed {
        /// The look this answers.
        id: u32,
        /// Why.
        fault: NewsFault,
    },
}

/// The kinds a news reply may be.
pub(crate) const KINDS: &[Kind] = &[Kind::NewsFound, Kind::NewsFailed];

impl NewsReply {
    /// Reads one answer from the news job.
    ///
    /// # Errors
    /// Any `IpcError`, `Closed` when the job ended between frames; the stream is out of step after any other.
    pub fn read<R: Read + ?Sized>(r: &mut R) -> Result<Self, IpcError> {
        let head = Head::read(r, KINDS)?;
        let (id, mut p) = (head.id, Payload::new(r, head.len));
        let reply = match head.kind {
            Kind::NewsFound => Self::Newest {
                id,
                version: AppVersion::new(p.u16()?, p.u16()?, p.u16()?),
            },
            Kind::NewsFailed => {
                let fault = NewsFault::from_code(p.byte()?).ok_or(IpcError::BadField)?;
                Self::Failed { id, fault }
            }
            _ => return Err(IpcError::BadKind),
        };
        p.end()?;
        Ok(reply)
    }

    /// Writes this answer as one frame, then flushes.
    ///
    /// # Errors
    /// `Io` when the stream fails.
    pub fn write<W: Write + ?Sized>(&self, w: &mut W) -> Result<(), IpcError> {
        let mut put = Put(w);
        match self {
            Self::Newest { id, version } => {
                write_head(put.0, Kind::NewsFound, *id, VERSION_LEN)?;
                put.u16(version.major)?;
                put.u16(version.minor)?;
                put.u16(version.patch)?;
            }
            Self::Failed { id, fault } => {
                write_head(put.0, Kind::NewsFailed, *id, FAILED_LEN)?;
                put.byte(fault.code())?;
            }
        }
        put.0.flush()?;
        Ok(())
    }

    /// The look this answers.
    #[must_use]
    pub const fn id(&self) -> u32 {
        match self {
            Self::Newest { id, .. } | Self::Failed { id, .. } => *id,
        }
    }
}
