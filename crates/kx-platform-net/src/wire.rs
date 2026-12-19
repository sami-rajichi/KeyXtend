//! One HTTP/1.1 request over a stream, for the systems whose own client is not used (ADR-0102): its head and body go
//! out, `httparse` reads the answer's head and chunks, and the connection carries nothing else.

pub(crate) mod ask;
mod body;
mod dial;
mod head;
mod line;

pub(crate) use {dial::dial, line::Line};

#[cfg(test)]
pub(crate) use {body::LINE_BYTES, dial::share, head::HEAD_BYTES};

use crate::{Call, NetError, Reply, wait_ms};
use std::io::{self, ErrorKind, Read, Write};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The most bytes one read of the stream takes into the buffer.
const PIECE: usize = 8 * 1024;
/// The buffer's whole room: the longest head and the piece read behind it, so it never grows.
const ROOM: usize = head::HEAD_BYTES + PIECE;

/// Sends `call` over `stream` and reads the answer's head; the reply's body reads the stream to its end. The caller
/// has checked the call's head (`Call::check`).
///
/// # Errors
/// `Stopped` once the call's stop is set, `Server` for an answer that cannot be read, else `fault`'s.
pub(crate) fn exchange<S>(mut stream: S, call: &Call<'_>) -> Result<Reply, NetError>
where
    S: Read + Write + Send + 'static,
{
    let head = ask::head(call)?;
    call.stopped()?;
    stream.write_all(&head).map_err(|e| fault(&e))?;
    call.upload(|chunk| stream.write_all(chunk).map_err(|e| fault(&e)))?;
    stream.flush().map_err(|e| fault(&e))?;
    reply(stream, call.keep, Instant::now() + wait(call.stall_s))
}

/// How long a step of a request waits: `wait_ms` of `stall_s`.
pub(crate) fn wait(stall_s: u16) -> Duration {
    Duration::from_millis(wait_ms(stall_s).into())
}

/// Reads the answer on `stream`: its whole head before `until`, with the headers `keep` names, then its body as it is
/// asked for.
///
/// # Errors
/// `Stall` for a head not whole by `until`, else as `exchange`.
pub(crate) fn reply<S>(stream: S, keep: &[&str], until: Instant) -> Result<Reply, NetError>
where
    S: Read + Send + 'static,
{
    let mut wire = Wire::new(stream)?;
    let (head, ends) = head::read(&mut wire, keep, until)?;
    let body = Box::new(body::WireBody::new(wire, ends));
    Ok(Reply { head, body })
}

/// A stream's error as a `NetError`: a wait that ran out is a stall, and anything else, TLS's refusals included, a
/// broken connection.
pub(crate) fn fault(e: &io::Error) -> NetError {
    match e.kind() {
        ErrorKind::WouldBlock | ErrorKind::TimedOut => NetError::Stall,
        _ => NetError::Net,
    }
}

/// A stream with the bytes read past what was asked, so a head and the body's start may come together. They may be a
/// dictated text, so their buffer is wiped and sized once.
struct Wire<S> {
    stream: S,
    kept: Zeroizing<Vec<u8>>,
    /// Bytes of `kept` already used.
    used: usize,
}

impl<S: Read> Wire<S> {
    /// `stream`, nothing read yet.
    ///
    /// # Errors
    /// `Internal` when the buffer's room cannot be had.
    fn new(stream: S) -> Result<Self, NetError> {
        let mut kept = Zeroizing::new(Vec::new());
        kept.try_reserve_exact(ROOM)
            .map_err(|_| NetError::Internal)?;
        Ok(Self {
            stream,
            kept,
            used: 0,
        })
    }

    /// The bytes read and not used yet.
    fn unread(&self) -> &[u8] {
        self.kept.get(self.used..).unwrap_or_default()
    }

    /// Marks the first `n` unread bytes used.
    fn use_up(&mut self, n: usize) {
        self.used = (self.used + n).min(self.kept.len());
    }

    /// Reads another piece behind the unread bytes and says how many came; 0 means the stream ended.
    fn more(&mut self) -> Result<usize, NetError> {
        self.kept.drain(..self.used);
        self.used = 0;
        let old = self.kept.len();
        self.kept.resize(old + PIECE, 0);
        let got = read(
            &mut self.stream,
            self.kept.get_mut(old..).unwrap_or_default(),
        );
        self.kept.truncate(old + *got.as_ref().unwrap_or(&0));
        got
    }

    /// Gives the next bytes into `buf`: the kept ones first, then the stream's; 0 means the stream ended.
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, NetError> {
        let kept = self.unread();
        if kept.is_empty() {
            return read(&mut self.stream, buf);
        }
        let n = kept.len().min(buf.len());
        for (to, from) in buf.iter_mut().zip(kept) {
            *to = *from;
        }
        self.use_up(n);
        Ok(n)
    }
}

/// Reads once from `stream`, again when a signal cut the wait.
fn read(stream: &mut impl Read, buf: &mut [u8]) -> Result<usize, NetError> {
    loop {
        match stream.read(buf) {
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            got => return got.map_err(|e| fault(&e)),
        }
    }
}
