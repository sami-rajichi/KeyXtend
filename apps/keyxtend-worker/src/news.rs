//! The news job (ADR-0111): `keyxtend-worker news` reads the one small file that names the newest version, over HTTPS
//! from the ask's own host and no other, and answers its three numbers or one fixed fault. Nothing else of the file
//! leaves this program.

use crate::serve::{self, Answer, Asked};
use kx_ipc::{AppVersion, IpcError, NewsAsk, NewsFault, NewsReply, rules::https_host};
use kx_platform_net::{Body, Get, Http};
use serde::Deserialize;
use std::borrow::Cow;
use std::io::{Read, Write};

/// The most bytes one read of the file takes.
const BUF: usize = 1024;
/// What the file's one JSON object opens with.
const OPEN: &[u8] = b"{";

/// The file: the newest version as three plain numbers. Other names are passed over, so a later file may say more.
#[derive(Deserialize)]
struct File {
    version: String,
}

impl Asked for NewsAsk<'static> {
    type Reply = NewsReply;

    fn next<R: Read + ?Sized>(r: &mut R) -> Result<Self, IpcError> {
        Self::read(r)
    }

    fn id(&self) -> Option<u32> {
        match self {
            Self::Bye => None,
            Self::Look { id, .. } => Some(*id),
        }
    }
}

impl Answer for NewsReply {
    fn internal(id: u32) -> Self {
        let fault = NewsFault::Internal;
        Self::Failed { id, fault }
    }

    fn send<W: Write + ?Sized>(&self, w: &mut W) -> Result<(), IpcError> {
        self.write(w)
    }
}

/// The news job: `run` with every panic kept off stderr.
///
/// # Errors
/// As `run`.
pub fn serve<R, W>(r: &mut R, w: &mut W, http: &dyn Http) -> Result<(), IpcError>
where
    R: Read + ?Sized,
    W: Write + ?Sized,
{
    serve::hush();
    run(r, w, http)
}

/// Answers each look read from `r` on `w` over `http`, until goodbye or the end of input.
///
/// # Errors
/// The first frame that cannot be read or written.
pub fn run<R, W>(r: &mut R, w: &mut W, http: &dyn Http) -> Result<(), IpcError>
where
    R: Read + ?Sized,
    W: Write + ?Sized,
{
    serve::serve(r, w, |ask: NewsAsk<'static>| reply(&ask, http))
}

/// The version the file `ask` names, or why none was read.
fn reply(ask: &NewsAsk<'_>, http: &dyn Http) -> NewsReply {
    let id = ask.id();
    let NewsAsk::Look {
        url,
        max_bytes,
        stall_s,
        ..
    } = ask
    else {
        return NewsReply::internal(id);
    };
    match file(http, url, *max_bytes, *stall_s).and_then(|bytes| named(&bytes)) {
        Ok(version) => NewsReply::Newest { id, version },
        Err(fault) => NewsReply::Failed { id, fault },
    }
}

/// The file at `url`, answered by its own host and at most `max` bytes long.
fn file(http: &dyn Http, url: &str, max: u32, stall_s: u16) -> Result<Vec<u8>, NewsFault> {
    let hosts = [Cow::Borrowed(https_host(url))];
    let ask = Get {
        url,
        hosts: &hosts,
        from: 0,
        stall_s,
    };
    let mut answer = http.get(&ask)?;
    if answer.total.is_some_and(|total| total > u64::from(max)) {
        return Err(NewsFault::TooBig);
    }
    let max = usize::try_from(max).map_err(|_| NewsFault::TooBig)?;
    whole(answer.body.as_mut(), max)
}

/// Every byte of `body`, refused as soon as it passes `max`.
fn whole(body: &mut dyn Body, max: usize) -> Result<Vec<u8>, NewsFault> {
    let (mut bytes, mut buf) = (Vec::new(), [0; BUF]);
    loop {
        let n = body.read(&mut buf)?;
        if n == 0 {
            return Ok(bytes);
        }
        if bytes.len() + n > max {
            return Err(NewsFault::TooBig);
        }
        bytes.extend_from_slice(buf.get(..n).ok_or(NewsFault::Internal)?);
    }
}

/// The version `bytes` name; serde would also take a bare list, which no such file is.
fn named(bytes: &[u8]) -> Result<AppVersion, NewsFault> {
    if !bytes.trim_ascii_start().starts_with(OPEN) {
        return Err(NewsFault::BadFile);
    }
    let file: File = serde_json::from_slice(bytes).map_err(|_| NewsFault::BadFile)?;
    AppVersion::parse(&file.version).ok_or(NewsFault::BadFile)
}

#[cfg(test)]
mod tests;
