//! An answer's body, read to the end its head named; a connection that goes before it is a fault, never an end.

use super::Wire;
use super::head::Ends;
use crate::{Body, NetError};
use httparse::{Status, parse_chunk_size};
use std::io::Read;

/// The longest line that names a chunk's size, its notes included.
pub(crate) const LINE_BYTES: usize = 1024;
/// Ends a chunk's bytes.
const CRLF: &[u8] = b"\r\n";

/// Where the body stands.
enum Left {
    /// This many bytes to its end.
    Bytes(u64),
    /// Everything until the connection closes.
    Rest,
    /// A chunk's size comes next.
    Size,
    /// This many bytes of a chunk, then the line's end.
    Chunk(u64),
}

/// A body read from its connection, which closes when this is dropped.
pub(super) struct WireBody<S> {
    wire: Wire<S>,
    left: Left,
}

impl<S: Read> WireBody<S> {
    /// The body of `wire`'s answer, which ends as `ends` says.
    pub(super) fn new(wire: Wire<S>, ends: Ends) -> Self {
        let left = match ends {
            Ends::After(n) => Left::Bytes(n),
            Ends::Chunks => Left::Size,
            Ends::Close => Left::Rest,
        };
        Self { wire, left }
    }

    /// Reads at most `most` bytes into `buf`; how many came, and how many of `most` are left.
    ///
    /// # Errors
    /// `Net` when the connection ended first.
    fn part(&mut self, buf: &mut [u8], most: u64) -> Result<(usize, u64), NetError> {
        let room = usize::try_from(most).map_or(buf.len(), |n| n.min(buf.len()));
        let got = self.wire.read(buf.get_mut(..room).unwrap_or_default())?;
        let read = u64::try_from(got).map_err(|_| NetError::Internal)?;
        if got == 0 {
            return Err(NetError::Net);
        }
        Ok((got, most - read.min(most)))
    }

    /// Reads the next chunk's size.
    ///
    /// # Errors
    /// `Server` for a line that names none or is past `LINE_BYTES`; `Net` when the connection ended first.
    fn size(&mut self) -> Result<u64, NetError> {
        loop {
            let line = self.wire.unread();
            // `httparse` reads a line without a digit as size 0, which would end a cut body as if it were whole.
            if line.first().is_some_and(|b| !b.is_ascii_hexdigit()) {
                return Err(NetError::Server);
            }
            match parse_chunk_size(line) {
                Ok(Status::Complete((used, size))) => {
                    self.wire.use_up(used);
                    return Ok(size);
                }
                Ok(Status::Partial) if self.wire.unread().len() < LINE_BYTES => self.need()?,
                _ => return Err(NetError::Server),
            }
        }
    }

    /// Reads the line's end behind a chunk's bytes.
    ///
    /// # Errors
    /// `Server` for anything else there; `Net` when the connection ended first.
    fn edge(&mut self) -> Result<(), NetError> {
        while self.wire.unread().len() < CRLF.len() {
            self.need()?;
        }
        if !self.wire.unread().starts_with(CRLF) {
            return Err(NetError::Server);
        }
        self.wire.use_up(CRLF.len());
        Ok(())
    }

    /// Reads more of the stream, which must still have some.
    fn need(&mut self) -> Result<(), NetError> {
        match self.wire.more()? {
            0 => Err(NetError::Net),
            _ => Ok(()),
        }
    }
}

impl<S: Read + Send> Body for WireBody<S> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, NetError> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            match self.left {
                Left::Bytes(0) => return Ok(0),
                Left::Bytes(n) => {
                    let (got, left) = self.part(buf, n)?;
                    self.left = Left::Bytes(left);
                    return Ok(got);
                }
                Left::Rest => return self.wire.read(buf),
                // The last chunk ends the body; the notes a server may add behind it are never read.
                Left::Size => {
                    self.left = match self.size()? {
                        0 => Left::Bytes(0),
                        n => Left::Chunk(n),
                    }
                }
                Left::Chunk(0) => {
                    self.edge()?;
                    self.left = Left::Size;
                }
                Left::Chunk(n) => {
                    let (got, left) = self.part(buf, n)?;
                    self.left = Left::Chunk(left);
                    return Ok(got);
                }
            }
        }
    }
}
