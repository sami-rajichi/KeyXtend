//! An answer's head: its status and the headers the rules read, and how its body ends (RFC 9112 §6.3).

use super::Wire;
use crate::range::length;
use crate::{Head, NetError};
use httparse::{Header, Response, Status};
use kx_ipc::MAX_URL_BYTES;
use std::io::Read;
use std::ops::Range;
use std::time::Instant;

/// The most bytes an answer's head may take, its interim answers included: what `WinHTTP` allows by default.
pub(crate) const HEAD_BYTES: usize = 64 * 1024;
/// The most headers an answer may hold.
const HEADERS: usize = 128;
/// The statuses that come before the answer itself.
const INTERIM: Range<u16> = 100..200;
/// The statuses whose answer has no body: no content, and not modified.
const BARE: [u16; 2] = [204, 304];
/// The headers the rules read.
const LOCATION: &str = "Location";
const LENGTH: &str = "Content-Length";
const RANGE: &str = "Content-Range";
const CODING: &str = "Transfer-Encoding";
/// The one transfer coding read; an answer in any other is refused, as none is ever asked for.
const CHUNKED: &str = "chunked";

/// How an answer's body ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ends {
    /// After this many bytes.
    After(u64),
    /// With its last chunk.
    Chunks,
    /// As the server closes the connection.
    Close,
}

/// Reads the answer's head from `wire`, its interim answers skipped, with each header named in `keep` that it holds.
///
/// # Errors
/// `Server` for a head that cannot be read, or past `HEAD_BYTES`; `Stall` when it is not whole by `until`; `Net` when
/// the server went first.
pub(super) fn read<S: Read>(
    wire: &mut Wire<S>,
    keep: &[&str],
    until: Instant,
) -> Result<(Head, Ends), NetError> {
    let mut left = HEAD_BYTES;
    loop {
        if let Some((used, head, ends)) = parse(wire.unread(), keep)? {
            left = left.checked_sub(used).ok_or(NetError::Server)?;
            wire.use_up(used);
            if !INTERIM.contains(&head.status) {
                return Ok((head, ends));
            }
        } else if wire.unread().len() >= left {
            return Err(NetError::Server);
        } else if Instant::now() >= until {
            return Err(NetError::Stall);
        } else if wire.more()? == 0 {
            return Err(NetError::Net);
        }
    }
}

/// The head `bytes` start with, its length and how its body ends; none while it is not whole.
fn parse(bytes: &[u8], keep: &[&str]) -> Result<Option<(usize, Head, Ends)>, NetError> {
    let mut room = [httparse::EMPTY_HEADER; HEADERS];
    let mut answer = Response::new(&mut room);
    let Status::Complete(used) = answer.parse(bytes).map_err(|_| NetError::Server)? else {
        return Ok(None);
    };
    let (status, headers) = (answer.code.ok_or(NetError::Server)?, &*answer.headers);
    let ends = ends(status, headers)?;
    let mut extra = Vec::with_capacity(keep.len());
    for name in keep {
        if let Some(value) = text(headers, name)? {
            extra.push(((*name).to_owned(), value));
        }
    }
    // Chunks say where the body ends, so a length beside them means nothing (RFC 9112 §6.3).
    let length = if ends == Ends::Chunks {
        None
    } else {
        text(headers, LENGTH)?
    };
    let head = Head {
        status,
        location: text(headers, LOCATION)?,
        length,
        range: text(headers, RANGE)?,
        extra,
    };
    Ok(Some((used, head, ends)))
}

/// How the body of an answer with `status` and `headers` ends.
///
/// # Errors
/// `Server` for a coding other than chunks, and for a length that is no number or that another one contradicts.
fn ends(status: u16, headers: &[Header<'_>]) -> Result<Ends, NetError> {
    if BARE.contains(&status) {
        return Ok(Ends::After(0));
    }
    let mut codings = named(headers, CODING);
    if let Some(coding) = codings.next() {
        let chunks = coding.trim_ascii().eq_ignore_ascii_case(CHUNKED.as_bytes());
        let alone = chunks && codings.next().is_none();
        return alone.then_some(Ends::Chunks).ok_or(NetError::Server);
    }
    let mut told = None;
    for value in named(headers, LENGTH) {
        let value = str::from_utf8(value).map_err(|_| NetError::Server)?;
        let n = length(Some(value))?;
        if told.is_some() && told != n {
            return Err(NetError::Server);
        }
        told = n;
    }
    Ok(told.map_or(Ends::Close, Ends::After))
}

/// The values of every header called `name`, in any case.
fn named<'a>(headers: &'a [Header<'a>], name: &'a str) -> impl Iterator<Item = &'a [u8]> {
    let found = headers
        .iter()
        .filter(move |h| h.name.eq_ignore_ascii_case(name));
    found.map(|h| h.value)
}

/// The first header called `name`; none when the answer has none.
///
/// # Errors
/// `Server` for one that is not text, or longer than the longest address.
fn text(headers: &[Header<'_>], name: &str) -> Result<Option<String>, NetError> {
    let Some(value) = named(headers, name).next() else {
        return Ok(None);
    };
    if value.len() > MAX_URL_BYTES {
        return Err(NetError::Server);
    }
    let value = str::from_utf8(value).map_err(|_| NetError::Server)?;
    Ok(Some(value.trim().to_owned()))
}
