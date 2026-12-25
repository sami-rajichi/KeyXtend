//! The libraries a Linux program or library needs, the folders it searches for them and the versions it asks of them,
//! read from its ELF dynamic section without running it; only 64-bit little-endian files read.

use std::collections::BTreeSet;
use std::path::Path;

use super::StageError;
use super::walk::Links;
use crate::devtools::{DevError, paths};

/// The extension of Linux libraries; a versioned name adds its numbers after it, as `libQt6Core.so.6` does.
pub(super) const LIB_EXT: &str = "so";
/// The loader's token for the folder of the file that searches, in both of its spellings.
pub(super) const ORIGIN: [&str; 2] = ["$ORIGIN", "${ORIGIN}"];
/// What separates the folders of one search list.
const LIST_SEP: char = ':';
/// What separates a library's name from its version numbers, and those numbers from each other.
const DOT: char = '.';

/// The ELF magic, then where the file keeps its class and byte order, and the values of a 64-bit little-endian file.
const MAGIC: &[u8] = b"\x7fELF";
const CLASS_AT: usize = 4;
const CLASS_64: u8 = 2;
const DATA_AT: usize = 5;
const DATA_LE: u8 = 1;
/// Where the file header keeps the program headers' place, their length and their count.
const PH_OFF_AT: usize = 0x20;
const PH_LEN_AT: usize = 0x36;
const PH_COUNT_AT: usize = 0x38;
/// A program header's type, place in the file, place in memory and size in the file.
const P_TYPE_AT: usize = 0;
const P_OFFSET_AT: usize = 8;
const P_VADDR_AT: usize = 16;
const P_FILESZ_AT: usize = 32;
/// The program header types of a loaded segment and of the dynamic section.
const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
/// A dynamic entry's length, and the place of its value after its tag.
const DYN_LEN: usize = 16;
const DYN_VAL_AT: usize = 8;
/// The dynamic tags the reader takes: the end, a needed library, the string table and its size, the two search lists,
/// and the version table (`.gnu.version_r`).
const DT_NULL: u64 = 0;
const DT_NEEDED: u64 = 1;
const DT_STRTAB: u64 = 5;
const DT_STRSZ: u64 = 10;
const DT_RPATH: u64 = 15;
const DT_RUNPATH: u64 = 29;
const DT_VERNEED: u64 = 0x6fff_fffe;
/// The length of a version table's records, both of a library and of one version asked of it.
const VER_LEN: usize = 16;
/// Where a library's record keeps the way to its first version and to the next library, from its own start.
const VN_AUX_AT: usize = 8;
const VN_NEXT_AT: usize = 12;
/// Where a version's record keeps its flags, its name and the way to the next one, from its own start.
const VNA_FLAGS_AT: usize = 4;
const VNA_NAME_AT: usize = 8;
const VNA_NEXT_AT: usize = 12;
/// The flag of a version the loader goes on without.
const VER_FLG_WEAK: u16 = 2;

/// What `bytes` asks the loader for; `None` when it is not a well-formed 64-bit little-endian ELF file, which names each
/// of its tables once. A file with no dynamic section needs nothing.
pub(crate) fn links(bytes: &[u8]) -> Option<Links> {
    let ident = (bytes.get(CLASS_AT)?, bytes.get(DATA_AT)?);
    if bytes.get(..MAGIC.len())? != MAGIC || ident != (&CLASS_64, &DATA_LE) {
        return None;
    }
    let segments = segments(bytes)?;
    let Some(dynamic) = segments.iter().find(|s| s.kind == PT_DYNAMIC) else {
        return Some(Links::default());
    };
    let entries = entries(bytes, dynamic)?;
    // A repeated tag is malformed: the loader keeps the last one, so another could hide what the file asks for.
    let value = |tag: u64| {
        let mut all = entries.iter().filter(|(t, _)| *t == tag);
        let first = all.next().map(|(_, v)| *v);
        all.next().is_none().then_some(first)
    };
    let start = offset(&segments, value(DT_STRTAB)??)?;
    let end = start.checked_add(usize::try_from(value(DT_STRSZ)??).ok()?)?;
    let table = bytes.get(start..end)?;
    let texts = |tag: u64| -> Option<Vec<String>> {
        let at = entries.iter().filter(|(t, _)| *t == tag);
        at.map(|(_, v)| text_at(table, usize::try_from(*v).ok()?))
            .collect()
    };
    let list = |tag: u64| -> Option<Vec<String>> {
        Some(texts(tag)?.iter().flat_map(|l| split(l)).collect())
    };
    let asked = match value(DT_VERNEED)? {
        Some(at) => versions(bytes, offset(&segments, at)?, table)?,
        None => BTreeSet::new(),
    };
    Some(Links {
        needed: texts(DT_NEEDED)?,
        runpath: list(DT_RUNPATH)?,
        rpath: list(DT_RPATH)?,
        versions: asked.into_iter().collect(),
    })
}

/// The versions the version table at `start` asks for, with their names in `table`, without the weak ones. A table with
/// more records than the file has room for goes over some again, so it is malformed.
fn versions(bytes: &[u8], start: usize, table: &[u8]) -> Option<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let mut room = bytes.len() / VER_LEN;
    for lib in chain(bytes, start, VN_NEXT_AT, &mut room)? {
        let first = lib.checked_add(way(bytes, lib, VN_AUX_AT)?)?;
        for at in chain(bytes, first, VNA_NEXT_AT, &mut room)? {
            let flags = u16_at(bytes, at.checked_add(VNA_FLAGS_AT)?)?;
            let name = u32_at(bytes, at.checked_add(VNA_NAME_AT)?)?;
            if flags & VER_FLG_WEAK == 0 {
                found.insert(text_at(table, usize::try_from(name).ok()?)?);
            }
        }
    }
    Some(found)
}

/// The places of the version table's records from `start` on, each naming the next with its field `next`, as the loader
/// goes from one to another; it only goes forward, so it ends. Each takes one of the records `room` has left.
fn chain(bytes: &[u8], start: usize, next: usize, room: &mut usize) -> Option<Vec<usize>> {
    let mut places = Vec::new();
    let mut at = start;
    loop {
        *room = room.checked_sub(1)?;
        places.push(at);
        match way(bytes, at, next)? {
            0 => return Some(places),
            way => at = at.checked_add(way)?,
        }
    }
}

/// How far on the record at `at` points with its field `field`, zero for nowhere; a place inside the record itself is
/// malformed.
fn way(bytes: &[u8], at: usize, field: usize) -> Option<usize> {
    let way = usize::try_from(u32_at(bytes, at.checked_add(field)?)?).ok()?;
    (way == 0 || way >= VER_LEN).then_some(way)
}

/// One program header: its type, and its places and size.
struct Segment {
    kind: u32,
    offset: u64,
    vaddr: u64,
    filesz: u64,
}

/// Every program header of `bytes`.
fn segments(bytes: &[u8]) -> Option<Vec<Segment>> {
    let start = usize::try_from(u64_at(bytes, PH_OFF_AT)?).ok()?;
    let len = usize::from(u16_at(bytes, PH_LEN_AT)?);
    let count = usize::from(u16_at(bytes, PH_COUNT_AT)?);
    let one = |i: usize| {
        let at = start.checked_add(i.checked_mul(len)?)?;
        Some(Segment {
            kind: u32_at(bytes, at.checked_add(P_TYPE_AT)?)?,
            offset: u64_at(bytes, at.checked_add(P_OFFSET_AT)?)?,
            vaddr: u64_at(bytes, at.checked_add(P_VADDR_AT)?)?,
            filesz: u64_at(bytes, at.checked_add(P_FILESZ_AT)?)?,
        })
    };
    (0..count).map(one).collect()
}

/// The dynamic section's entries, as tag and value, up to its end entry.
fn entries(bytes: &[u8], dynamic: &Segment) -> Option<Vec<(u64, u64)>> {
    let start = usize::try_from(dynamic.offset).ok()?;
    let len = usize::try_from(dynamic.filesz).ok()?;
    let section = bytes.get(start..start.checked_add(len)?)?;
    let mut found = Vec::new();
    for entry in section.as_chunks::<DYN_LEN>().0 {
        let tag = u64_at(entry, 0)?;
        if tag == DT_NULL {
            return Some(found);
        }
        found.push((tag, u64_at(entry, DYN_VAL_AT)?));
    }
    None
}

/// The file place of memory place `vaddr`, from the loaded segment that holds it.
fn offset(segments: &[Segment], vaddr: u64) -> Option<usize> {
    let holds = |s: &&Segment| {
        s.kind == PT_LOAD && vaddr.checked_sub(s.vaddr).is_some_and(|d| d < s.filesz)
    };
    let segment = segments.iter().find(holds)?;
    usize::try_from(segment.offset.checked_add(vaddr - segment.vaddr)?).ok()
}

/// The folders of one search list, empty entries kept, as the loader reads an empty one as the current folder.
fn split(list: &str) -> Vec<String> {
    list.split(LIST_SEP).map(str::to_string).collect()
}

/// The two bytes at `at`, little-endian.
fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let b = bytes.get(at..at.checked_add(size_of::<u16>())?)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

/// The four bytes at `at`, little-endian.
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at.checked_add(size_of::<u32>())?)?;
    Some(u32::from_le_bytes(b.try_into().ok()?))
}

/// The eight bytes at `at`, little-endian.
fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    let b = bytes.get(at..at.checked_add(size_of::<u64>())?)?;
    Some(u64::from_le_bytes(b.try_into().ok()?))
}

/// The NUL-ended text at `at`; a name with no end is malformed.
fn text_at(bytes: &[u8], at: usize) -> Option<String> {
    let rest = bytes.get(at..)?;
    let end = rest.iter().position(|b| *b == 0)?;
    Some(String::from_utf8_lossy(&rest[..end]).into_owned())
}

/// True if `path` names a Linux library: `.so`, or `.so` then version numbers.
pub(super) fn is_lib(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    let name = name.unwrap_or_default();
    let ext = format!("{DOT}{LIB_EXT}");
    let numbers = |v: &str| {
        v.split(DOT)
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let versioned = name
        .split_once(&format!("{ext}{DOT}"))
        .is_some_and(|(stem, v)| !stem.is_empty() && numbers(v));
    versioned || name.len() > ext.len() && name.ends_with(&ext)
}

/// What the file at `path` asks the loader for.
pub(crate) fn read(path: &Path) -> Result<Links, DevError> {
    let bytes = std::fs::read(path)?;
    links(&bytes).ok_or_else(|| StageError::BadElf(paths::text(path)).into())
}

#[cfg(test)]
mod tests;
