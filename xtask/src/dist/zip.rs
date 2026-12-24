//! A plain zip file, as Windows' Explorer opens it: each file deflated, names in UTF-8 with `/`, one fixed date, so
//! the same files always make the same zip. It holds under 4 GiB and 65,535 entries, so it needs no zip64.

use std::io::Write as _;

use flate2::write::DeflateEncoder;
use flate2::{Compression, Crc};

/// The records' signatures.
const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
/// Zip 2.0, which deflate and folders need; made on MS-DOS's attributes.
const VERSION: u16 = 20;
/// The flag for UTF-8 names.
const UTF8: u16 = 1 << 11;
/// How an entry is kept.
const DEFLATE: u16 = 8;
const STORED: u16 = 0;
/// 1980-01-01 at midnight, zip's first day, for every entry.
const DATE: u16 = (1 << 5) | 1;
const TIME: u16 = 0;
/// MS-DOS's attribute of a folder, and the end of a folder's name.
const FOLDER_ATTR: u32 = 0x10;
const SEP: char = '/';

/// A zip being written in memory.
pub(super) struct Zip {
    out: Vec<u8>,
    central: Vec<u8>,
    count: u16,
    level: Compression,
}

/// One entry's record fields.
struct Entry<'a> {
    name: &'a str,
    method: u16,
    crc: u32,
    packed: u32,
    size: u32,
    attr: u32,
}

impl Zip {
    /// An empty zip deflating at `level`.
    pub(super) fn new(level: u32) -> Self {
        Self {
            out: Vec::new(),
            central: Vec::new(),
            count: 0,
            level: Compression::new(level),
        }
    }

    /// Adds the file `name`, a relative `/`-separated path, with `bytes`.
    pub(super) fn file(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let mut crc = Crc::new();
        crc.update(bytes);
        let mut encoder = DeflateEncoder::new(Vec::new(), self.level);
        encoder.write_all(bytes).map_err(|e| e.to_string())?;
        let packed = encoder.finish().map_err(|e| e.to_string())?;
        let entry = Entry {
            name,
            method: DEFLATE,
            crc: crc.sum(),
            packed: small(packed.len(), name)?,
            size: small(bytes.len(), name)?,
            attr: 0,
        };
        self.add(&entry, &packed)
    }

    /// Adds the empty folder `name`, a relative `/`-separated path.
    pub(super) fn folder(&mut self, name: &str) -> Result<(), String> {
        let name = format!("{}{SEP}", name.trim_end_matches(SEP));
        let entry = Entry {
            name: &name,
            method: STORED,
            crc: 0,
            packed: 0,
            size: 0,
            attr: FOLDER_ATTR,
        };
        self.add(&entry, &[])
    }

    /// The whole zip, with its directory and end record.
    pub(super) fn finish(mut self) -> Result<Vec<u8>, String> {
        let at = small(self.out.len(), "the zip")?;
        let size = small(self.central.len(), "the zip's directory")?;
        let mut end = Vec::new();
        put32(&mut end, END);
        put16s(&mut end, &[0, 0, self.count, self.count]);
        put32(&mut end, size);
        put32(&mut end, at);
        put16(&mut end, 0);
        self.out.extend(self.central);
        self.out.extend(end);
        Ok(self.out)
    }

    /// Writes `entry`'s local record and `data`, and keeps its directory record.
    fn add(&mut self, entry: &Entry, data: &[u8]) -> Result<(), String> {
        let name = entry.name;
        if name.is_empty() || name.starts_with(SEP) || name.contains('\\') {
            return Err(format!("{name:?} is no relative zip name"));
        }
        self.count = self
            .count
            .checked_add(1)
            .ok_or("the zip holds too many entries")?;
        let at = small(self.out.len(), name)?;
        let len = u16::try_from(name.len()).map_err(|_| format!("{name} is too long"))?;
        put32(&mut self.out, LOCAL);
        put16s(&mut self.out, &[VERSION, UTF8, entry.method, TIME, DATE]);
        sizes(&mut self.out, entry);
        put16s(&mut self.out, &[len, 0]);
        self.out.extend(name.as_bytes());
        self.out.extend(data);
        let c = &mut self.central;
        put32(c, CENTRAL);
        put16s(c, &[VERSION, VERSION, UTF8, entry.method, TIME, DATE]);
        sizes(c, entry);
        put16s(c, &[len, 0, 0, 0, 0]);
        put32(c, entry.attr);
        put32(c, at);
        c.extend(name.as_bytes());
        Ok(())
    }
}

/// `len` as a zip's 32-bit size, or why `what` is too big.
fn small(len: usize, what: &str) -> Result<u32, String> {
    u32::try_from(len).map_err(|_| format!("{what} is over 4 GiB"))
}

/// The entry's checksum and sizes.
fn sizes(out: &mut Vec<u8>, entry: &Entry) {
    put32(out, entry.crc);
    put32(out, entry.packed);
    put32(out, entry.size);
}

fn put16(out: &mut Vec<u8>, v: u16) {
    out.extend(v.to_le_bytes());
}

fn put16s(out: &mut Vec<u8>, vs: &[u16]) {
    for v in vs {
        put16(out, *v);
    }
}

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend(v.to_le_bytes());
}

#[cfg(test)]
pub(super) mod tests;
