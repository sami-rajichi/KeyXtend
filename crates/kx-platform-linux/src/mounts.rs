//! The disks in use on Linux (P15), from the kernel's list of mounts: the mount that holds a path, and whether another
//! machine or a program serves it, as a lost one could hang whoever touches it. The parse and the rules are pure and
//! tested everywhere.
#![cfg_attr(
    not(target_os = "linux"),
    allow(
        dead_code,
        reason = "Only Linux has this list; tests cover its parse everywhere."
    )
)]

use serde::Deserialize;
use std::path::Path;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("mounts.toml");
/// Linux's path separator.
const SEP: u8 = b'/';
/// What ends a line of the list, and what parts its fields.
const LINE_END: u8 = b'\n';
const FIELD_SEP: u8 = b' ';
/// What parts a file system from the program that serves it.
const PART: char = '.';
/// The octal digits after an escape, and the base they count in.
const ESCAPE_DIGITS: usize = 3;
const OCTAL: u32 = 8;

/// The shipped table; tests prove it parses, and without it no mount is known.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// Where the list is, how its lines read, and the file systems that are away.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    list: String,
    point_field: usize,
    optional_end: String,
    escape: String,
    away: Vec<String>,
}

/// One mount: its folder, and whether its disk is away. It has no `Debug`, as a folder may name the user.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Mount {
    pub point: Vec<u8>,
    pub away: bool,
}

/// The mounts of one moment, oldest first.
#[derive(Default)]
pub(crate) struct Mounts(Vec<Mount>);

impl Mounts {
    /// The mounts now; `None` when the kernel's list cannot be read.
    pub(crate) fn now() -> Option<Self> {
        let t = SHIPPED.as_ref()?;
        let text = std::fs::read(&t.list).ok()?;
        Some(t.parse(&text))
    }

    /// The mount that holds absolute path `path`: the longest that is the path or one of its folders. At equal length
    /// the later wins, as it was mounted over the earlier.
    pub(crate) fn holding(&self, path: &Path) -> Option<&Mount> {
        let path = path.as_os_str().as_encoded_bytes();
        let over = self.0.iter().filter(|m| holds(&m.point, path));
        over.max_by_key(|m| m.point.len())
    }

    /// The mounts inside `folder`, oldest first, each place once as it was mounted last.
    pub(crate) fn below(&self, folder: &str) -> impl Iterator<Item = &Mount> {
        let inside =
            move |m: &&Mount| m.point != folder.as_bytes() && holds(folder.as_bytes(), &m.point);
        let last = |(i, m): &(usize, &Mount)| !self.0[i + 1..].iter().any(|o| o.point == m.point);
        let each = self.0.iter().enumerate().filter(last);
        each.map(|(_, m)| m).filter(inside)
    }

    /// True when `path` lies on a disk another machine or a program serves.
    pub(crate) fn away(&self, path: &Path) -> bool {
        self.holding(path).is_some_and(|m| m.away)
    }
}

#[cfg(test)]
impl Mounts {
    /// The mounts in the list `text`, for other parts' tests.
    pub(crate) fn of(text: &[u8]) -> Self {
        SHIPPED
            .as_ref()
            .expect("the mounts table reads")
            .parse(text)
    }
}

impl Table {
    /// Every mount the list `text` holds, with its escapes decoded; a line without a mount point is left out.
    fn parse(&self, text: &[u8]) -> Mounts {
        let mount = |line: &[u8]| {
            let mut fields = line.split(|b| *b == FIELD_SEP);
            let point = fields.nth(self.point_field).filter(|f| !f.is_empty())?;
            let end = self.optional_end.as_bytes();
            let kind = fields.skip_while(|f| *f != end).nth(1);
            Some(Mount {
                point: self.unescape(point),
                away: kind.is_some_and(|k| self.is_away(k)),
            })
        };
        Mounts(text.split(|b| *b == LINE_END).filter_map(mount).collect())
    }

    /// True when file system `kind` is one the table calls away.
    fn is_away(&self, kind: &[u8]) -> bool {
        let kind = String::from_utf8_lossy(kind);
        let base = kind.split(PART).next();
        self.away.iter().any(|a| Some(a.as_str()) == base)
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

/// True when mount point `point` is `path` or one of its folders.
fn holds(point: &[u8], path: &[u8]) -> bool {
    path.strip_prefix(point).is_some_and(|rest| {
        rest.is_empty() || rest.first() == Some(&SEP) || point.last() == Some(&SEP)
    })
}

#[cfg(test)]
mod tests;
