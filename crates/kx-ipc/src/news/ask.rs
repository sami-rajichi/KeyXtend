//! What the host sends the news job: read the one small file that names the newest version, or goodbye.

use super::wire::URL;
use crate::code::Kind;
use crate::error::IpcError;
use crate::frame::{Head, write_head};
use crate::limits::{NEWS_BYTES, STALL_S};
use crate::rules::{https, within};
use crate::wire::{Payload, Put, Sink, Size};
use std::borrow::Cow;
use std::io::{Read, Write};

/// A message from the host to the news job; it borrows its address when written and owns it when read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewsAsk<'a> {
    /// Read the file at `url` and answer the version it names.
    Look {
        /// The look's id, which its answer repeats.
        id: u32,
        /// The file's address, within `rules::https`; only its own host may answer.
        url: Cow<'a, str>,
        /// The most bytes the file may hold, within `NEWS_BYTES`.
        max_bytes: u32,
        /// Seconds without a byte before the look stops, within `STALL_S`.
        stall_s: u16,
    },
    /// End: the news job exits after this frame.
    Bye,
}

/// The kinds a news ask may be.
pub(crate) const KINDS: &[Kind] = &[Kind::NewsLook, Kind::NewsBye];

impl NewsAsk<'_> {
    /// Reads one ask from the host.
    ///
    /// # Errors
    /// Any `IpcError`, `Closed` when the host ended between frames; the stream is out of step after any other.
    pub fn read<R: Read + ?Sized>(r: &mut R) -> Result<NewsAsk<'static>, IpcError> {
        let head = Head::read(r, KINDS)?;
        let (id, mut p) = (head.id, Payload::new(r, head.len));
        let ask = match head.kind {
            Kind::NewsLook => {
                let url = p.text(URL)?;
                https(&url)?;
                NewsAsk::Look {
                    id,
                    url: Cow::Owned(url),
                    max_bytes: within(p.u32()?, &NEWS_BYTES)?,
                    stall_s: within(p.u16()?, &STALL_S)?,
                }
            }
            Kind::NewsBye if id == 0 => NewsAsk::Bye,
            Kind::NewsBye => return Err(IpcError::Inconsistent),
            _ => return Err(IpcError::BadKind),
        };
        p.end()?;
        Ok(ask)
    }

    /// Writes this ask as one frame, then flushes.
    ///
    /// # Errors
    /// `BadField`, `TooLong` or `Inconsistent`, before any byte is written, for an ask the job would refuse; `Io`
    /// when the stream fails.
    pub fn write<W: Write + ?Sized>(&self, w: &mut W) -> Result<(), IpcError> {
        let mut size = Size::default();
        self.put(&mut size)?;
        let kind = match self {
            Self::Look { .. } => Kind::NewsLook,
            Self::Bye => Kind::NewsBye,
        };
        write_head(w, kind, self.id(), size.0)?;
        self.put(&mut Put(w))?;
        w.flush()?;
        Ok(())
    }

    /// Runs this ask's payload through `s`.
    fn put(&self, s: &mut dyn Sink) -> Result<(), IpcError> {
        let Self::Look {
            url,
            max_bytes,
            stall_s,
            ..
        } = self
        else {
            return Ok(());
        };
        s.field(URL, url.as_bytes())?;
        https(url)?;
        s.u32(within(*max_bytes, &NEWS_BYTES)?)?;
        s.u16(within(*stall_s, &STALL_S)?)
    }

    /// The look's id; goodbye's is 0.
    #[must_use]
    pub const fn id(&self) -> u32 {
        match self {
            Self::Look { id, .. } => *id,
            Self::Bye => 0,
        }
    }
}
