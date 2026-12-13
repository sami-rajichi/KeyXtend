//! The shelf's drive on Linux (P15): the bytes free to us through `statvfs`, and as its name the mount point that holds
//! the folder, read from the mount table. The table's parse and the pick are pure and tested everywhere.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only the Linux disk room reads the mount table; tests cover its parse everywhere."
    )
)]

use serde::Deserialize;
use std::sync::LazyLock;

#[cfg(target_os = "linux")]
pub use linux::LinuxDiskRoom;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("disk.toml");
/// Linux's path separator.
const SEP: u8 = b'/';
/// What ends a line of the mount table.
const LINE_END: u8 = b'\n';
/// What parts the fields of a line.
const FIELD_SEP: u8 = b' ';
/// The octal digits after an escape.
const ESCAPE_DIGITS: usize = 3;
/// The base those digits count in.
const OCTAL: u32 = 8;

/// The shipped table; tests prove it parses.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// Where the mount table is and how its lines read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    mounts: String,
    point_field: usize,
    escape: String,
}

impl Table {
    /// Every mount point in mount table `text`, oldest first, with its escapes decoded.
    fn points(&self, text: &[u8]) -> Vec<Vec<u8>> {
        text.split(|b| *b == LINE_END)
            .filter_map(|line| line.split(|b| *b == FIELD_SEP).nth(self.point_field))
            .filter(|field| !field.is_empty())
            .map(|field| self.unescape(field))
            .collect()
    }

    /// `field` with each escape and its three octal digits turned back into its byte; any other text stays.
    fn unescape(&self, field: &[u8]) -> Vec<u8> {
        let mark = self.escape.as_bytes();
        let mut out = Vec::with_capacity(field.len());
        let mut rest = field;
        while !rest.is_empty() {
            if let Some(byte) = rest.strip_prefix(mark).and_then(escaped) {
                out.push(byte);
                rest = &rest[mark.len() + ESCAPE_DIGITS..];
            } else {
                out.push(rest[0]);
                rest = &rest[1..];
            }
        }
        out
    }
}

/// The byte the three octal digits that start `after` name; none for anything else.
fn escaped(after: &[u8]) -> Option<u8> {
    let digits = after.get(..ESCAPE_DIGITS)?;
    if !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    u8::from_str_radix(std::str::from_utf8(digits).ok()?, OCTAL).ok()
}

/// The mount point in `points` that holds absolute path `path`: the longest that is the path or one of its folders. At
/// equal length the later wins, as it was mounted over the earlier.
fn pick<'a>(points: &'a [Vec<u8>], path: &[u8]) -> Option<&'a [u8]> {
    points
        .iter()
        .filter(|point| holds(point, path))
        .max_by_key(|point| point.len())
        .map(Vec::as_slice)
}

/// True when mount point `point` is `path` or one of its folders.
fn holds(point: &[u8], path: &[u8]) -> bool {
    path.strip_prefix(point).is_some_and(|rest| {
        rest.is_empty() || rest.first() == Some(&SEP) || point.last() == Some(&SEP)
    })
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{SHIPPED, pick};
    use kx_crypto::DiskRoom;
    use std::fs;
    use std::io::{self, ErrorKind};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    /// The Linux disk room: free bytes as an ordinary user may use them, and the mount point that holds a folder.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct LinuxDiskRoom;

    impl DiskRoom for LinuxDiskRoom {
        fn free(&self, path: &Path) -> io::Result<u64> {
            let room = rustix::fs::statvfs(path)?;
            Ok(room.f_bavail.saturating_mul(room.f_frsize))
        }

        fn drive(&self, path: &Path) -> io::Result<String> {
            let table = SHIPPED.as_ref().ok_or(ErrorKind::InvalidData)?;
            let real = fs::canonicalize(path)?;
            let points = table.points(&fs::read(&table.mounts)?);
            let point = pick(&points, real.as_os_str().as_bytes()).ok_or(ErrorKind::NotFound)?;
            Ok(String::from_utf8_lossy(point).into_owned())
        }
    }
}

#[cfg(test)]
mod tests;
