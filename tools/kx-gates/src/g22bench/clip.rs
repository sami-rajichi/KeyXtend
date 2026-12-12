//! A check clip's length, read from its WAV header: the data chunk's size over the format's byte rate; and the clip
//! played over and over to a length, for the trial's long take.
#![cfg(windows)]

use std::path::Path;

use kx_module_api::MS_PER_S;

/// A RIFF file's mark, the kind a WAV file names, and the two chunks the length needs.
const RIFF: &[u8] = b"RIFF";
const WAVE: &[u8] = b"WAVE";
const FMT: &[u8] = b"fmt ";
const DATA: &[u8] = b"data";
/// Bytes of a chunk's id, of a size or a rate, and of a block size.
const ID_LEN: usize = 4;
const WORD_LEN: usize = 4;
const HALF_LEN: usize = 2;
/// Where the first chunk starts: after the mark, the file's size and its kind.
const FIRST: usize = 12;
/// Where the byte rate and the block size, the bytes of one sample of every channel, sit in the format chunk's body.
const BYTE_RATE_AT: usize = 8;
const BLOCK_AT: usize = 12;

/// The length of the WAV sound in `bytes`, in ms; `None` for anything but a whole WAV file with a byte rate.
pub(super) fn length_ms(bytes: &[u8]) -> Option<u32> {
    let (fmt, data) = parts(bytes)?;
    let rate = word(fmt, BYTE_RATE_AT).filter(|r| *r > 0)?;
    let len = u64::try_from(data.len()).ok()?;
    u32::try_from(len * u64::from(MS_PER_S) / u64::from(rate)).ok()
}

/// The WAV sound in `bytes` played over and over until it lasts `ms`, in whole blocks, as a WAV file of the same
/// format; `None` for anything but a whole WAV file with a byte rate, a block size and a whole block of sound.
pub(super) fn repeated(bytes: &[u8], ms: u32) -> Option<Vec<u8>> {
    let (fmt, data) = parts(bytes)?;
    let rate = word(fmt, BYTE_RATE_AT).filter(|r| *r > 0)?;
    let block = usize::from(half(fmt, BLOCK_AT).filter(|b| *b > 0)?);
    let sound = data
        .get(..data.len() - data.len() % block)
        .filter(|s| !s.is_empty())?;
    let want = usize::try_from(u64::from(rate) * u64::from(ms) / u64::from(MS_PER_S)).ok()?;
    let long: Vec<u8> = sound
        .iter()
        .copied()
        .cycle()
        .take(want - want % block)
        .collect();
    let mut body = WAVE.to_vec();
    body.extend(put(FMT, fmt)?);
    body.extend(put(DATA, &long)?);
    put(RIFF, &body)
}

/// The clip at `path`'s length, in ms.
pub(crate) fn read_ms(path: &Path) -> Result<u32, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    length_ms(&bytes).ok_or_else(|| format!("{} is no WAV file", path.display()))
}

/// The bodies of a whole WAV file's format chunk and of its data chunk, which comes after it.
fn parts(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    if bytes.get(..ID_LEN)? != RIFF || bytes.get(FIRST - ID_LEN..FIRST)? != WAVE {
        return None;
    }
    let (mut fmt, mut at) = (None, FIRST);
    while let Some((id, body)) = chunk(bytes, at) {
        if id == FMT {
            fmt = Some(body);
        } else if id == DATA {
            return Some((fmt?, body));
        }
        // RIFF pads an odd body to an even length.
        let size = body.len() + body.len() % 2;
        at = at.saturating_add(ID_LEN + WORD_LEN + size);
    }
    None
}

/// The chunk at `at`: its id and its body, which must fit in `bytes`.
fn chunk(bytes: &[u8], at: usize) -> Option<(&[u8], &[u8])> {
    let id = bytes.get(at..at.checked_add(ID_LEN)?)?;
    let size = usize::try_from(word(bytes, at + ID_LEN)?).ok()?;
    let start = at + ID_LEN + WORD_LEN;
    Some((id, bytes.get(start..start.checked_add(size)?)?))
}

/// A chunk of `id` holding `body`, padded to an even length; `None` past a RIFF size.
fn put(id: &[u8], body: &[u8]) -> Option<Vec<u8>> {
    let size = u32::try_from(body.len()).ok()?;
    let mut out = [id, &size.to_le_bytes(), body].concat();
    if body.len() % 2 == 1 {
        out.push(0);
    }
    Some(out)
}

/// The little-endian number at `at` in `bytes`.
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let four = bytes.get(at..at.checked_add(WORD_LEN)?)?;
    Some(u32::from_le_bytes(four.try_into().ok()?))
}

/// The little-endian half word at `at` in `bytes`.
fn half(bytes: &[u8], at: usize) -> Option<u16> {
    let two = bytes.get(at..at.checked_add(HALF_LEN)?)?;
    Some(u16::from_le_bytes(two.try_into().ok()?))
}
