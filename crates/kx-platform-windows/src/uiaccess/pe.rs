//! Where a Windows program file's parts lie, read from its headers without running it. The file is outside data, so
//! every place is checked, and a damaged one, or one Windows could map another way, gives `None`. `cargo xtask` includes
//! this file by its path.

use std::ops::Range;

/// The DOS header's magic, and where it keeps the PE header's place.
pub(crate) const DOS_MAGIC: &[u8] = b"MZ";
pub(crate) const PE_AT: usize = 0x3C;
/// The PE header's magic, then the COFF header with its section count and optional-header size.
pub(crate) const PE_MAGIC: &[u8] = b"PE\0\0";
pub(crate) const COFF_LEN: usize = 20;
pub(crate) const SECTIONS_AT: usize = 2;
pub(crate) const OPT_SIZE_AT: usize = 16;
/// The optional header's magic for 32- and 64-bit images, and where each keeps its data directories.
pub(crate) const PE32: u16 = 0x10b;
pub(crate) const PE64: u16 = 0x20b;
pub(crate) const DIRS_AT_32: usize = 96;
pub(crate) const DIRS_AT_64: usize = 112;
pub(crate) const DIR_LEN: usize = 8;
/// The data-directory count, four bytes just before the directories.
pub(crate) const DIR_COUNT_LEN: usize = 4;
/// What the sections' places in memory are multiples of. Below a page, Windows maps the file as it lies.
pub(crate) const ALIGNMENT_AT: usize = 32;
pub(crate) const PAGE: u32 = 4096;
/// What a section's place in the file is at least a multiple of.
const SECTOR: u32 = 512;
/// A section header's length, and its sizes and places in memory and in the file.
pub(crate) const SECTION_LEN: usize = 40;
pub(crate) const V_SIZE_AT: usize = 8;
pub(crate) const VA_AT: usize = 12;
pub(crate) const RAW_SIZE_AT: usize = 16;
pub(crate) const RAW_AT: usize = 20;
/// The data directory of the relocations, the places Windows changes as it maps a program elsewhere than it asks.
const RELOCATIONS: usize = 5;
/// A block of them starts with its page and its length; each then takes its kind's bits and its place in that page.
const BLOCK_LEN: usize = 8;
const PLACE_BITS: u32 = 12;
/// The most bytes one changes.
const REACH: u32 = 8;

/// A data directory: where one part of the program starts, in memory but for the signature, and its length. An absent
/// part is all zero.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    /// Its start.
    pub at: u32,
    /// Its length.
    pub len: u32,
}

/// A program file's bytes, its data directories and its sections, which map places in memory to places in the file.
#[derive(Debug, Clone, Copy)]
pub struct Image<'a> {
    bytes: &'a [u8],
    dirs: usize,
    dir_count: usize,
    paged: bool,
    sections: usize,
    section_count: usize,
}

/// A section: its size and place in memory, and those in the file.
#[derive(Debug, Clone, Copy)]
struct Section {
    size: u32,
    at: u32,
    given: u32,
    place: u32,
}

impl Section {
    /// How far memory place `rva` lies inside it, by the larger of its sizes.
    fn claims(&self, rva: u32) -> Option<u32> {
        let most = self.size.max(self.given);
        rva.checked_sub(self.at).filter(|d| *d < most)
    }

    /// The file place of the byte `inside` it; `None` where the file gives none, or Windows would take another.
    fn file_place(&self, inside: u32) -> Option<usize> {
        let mapped = if self.size == 0 {
            self.given
        } else {
            self.size
        };
        let held = inside < mapped.min(self.given);
        let plain = self.place != 0 && self.place.is_multiple_of(SECTOR);
        let place = self.place.checked_add(inside).filter(|_| held && plain)?;
        usize::try_from(place).ok()
    }
}

impl<'a> Image<'a> {
    /// The image in `bytes`; `None` when their headers are no program's or library's.
    #[must_use]
    pub fn read(bytes: &'a [u8]) -> Option<Self> {
        if bytes.get(..DOS_MAGIC.len())? != DOS_MAGIC {
            return None;
        }
        let pe = usize::try_from(u32_at(bytes, PE_AT)?).ok()?;
        let coff = pe.checked_add(PE_MAGIC.len())?;
        if bytes.get(pe..coff)? != PE_MAGIC {
            return None;
        }
        let opt = coff.checked_add(COFF_LEN)?;
        let dirs = match u16_at(bytes, opt)? {
            PE32 => opt.checked_add(DIRS_AT_32)?,
            PE64 => opt.checked_add(DIRS_AT_64)?,
            _ => return None,
        };
        Some(Self {
            bytes,
            dirs,
            dir_count: usize::try_from(u32_at(bytes, dirs - DIR_COUNT_LEN)?).ok()?,
            paged: u32_at(bytes, opt + ALIGNMENT_AT)? >= PAGE,
            sections: opt.checked_add(usize::from(u16_at(bytes, coff + OPT_SIZE_AT)?))?,
            section_count: usize::from(u16_at(bytes, coff + SECTIONS_AT)?),
        })
    }

    /// The part in data directory `index`, empty when the image has fewer; `None` when the file ends before it.
    #[must_use]
    pub fn part(&self, index: usize) -> Option<Part> {
        if index >= self.dir_count {
            return Some(Part::default());
        }
        let at = self.dirs.checked_add(index.checked_mul(DIR_LEN)?)?;
        let len = u32_at(self.bytes, at.checked_add(size_of::<u32>())?)?;
        let at = u32_at(self.bytes, at)?;
        Some(Part { at, len })
    }

    /// The file place of memory place `rva`, from the one section that claims it; `None` where none or two do.
    #[must_use]
    pub fn place(&self, rva: u32) -> Option<usize> {
        let mut found = None;
        for i in 0..self.section_count {
            let section = self.section(i)?;
            if let Some(inside) = section.claims(rva)
                && found.replace(section.file_place(inside)).is_some()
            {
                return None;
            }
        }
        found?.filter(|_| self.paged)
    }

    /// The header of section `i`.
    fn section(&self, i: usize) -> Option<Section> {
        let at = self.sections.checked_add(i.checked_mul(SECTION_LEN)?)?;
        let head = self.bytes.get(at..at.checked_add(SECTION_LEN)?)?;
        Some(Section {
            size: u32_at(head, V_SIZE_AT)?,
            at: u32_at(head, VA_AT)?,
            given: u32_at(head, RAW_SIZE_AT)?,
            place: u32_at(head, RAW_AT)?,
        })
    }

    /// `Some` when no relocation reaches the headers or `part`, so Windows maps both as the file holds them.
    #[must_use]
    pub fn still(&self, part: Part) -> Option<()> {
        let table = self.part(RELOCATIONS)?;
        if table == Part::default() {
            return Some(());
        }
        let heads = self
            .sections
            .checked_add(self.section_count.checked_mul(SECTION_LEN)?)?;
        let heads = u32::try_from(heads).ok()?;
        let end = part.at.checked_add(part.len)?;
        let mut left = self.bytes.get(self.span(table)?)?;
        while !left.is_empty() {
            let page = u32_at(left, 0)?;
            let len = usize::try_from(u32_at(left, size_of::<u32>())?).ok()?;
            let (moves, []) = left.get(BLOCK_LEN..len)?.as_chunks() else {
                return None;
            };
            for m in moves.iter().map(|m| u32::from(u16::from_le_bytes(*m))) {
                let at = page.checked_add(m & ((1 << PLACE_BITS) - 1))?;
                let inside = at < end && at.checked_add(REACH)? > part.at;
                if m >> PLACE_BITS != 0 && (at < heads || inside) {
                    return None;
                }
            }
            left = left.get(len..)?;
        }
        Some(())
    }

    /// The file bytes of `part`, which lies in memory; `None` unless the file holds it whole, in one section.
    #[must_use]
    pub fn span(&self, part: Part) -> Option<Range<usize>> {
        let last = part.len.checked_sub(1)?;
        let start = self.place(part.at)?;
        let end = self.place(part.at.checked_add(last)?)?.checked_add(1)?;
        let whole = end.checked_sub(start)? == usize::try_from(part.len).ok()?;
        (whole && end <= self.bytes.len()).then_some(start..end)
    }
}

/// The two bytes at `at`, little-endian.
#[must_use]
pub fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let b = bytes.get(at..at.checked_add(size_of::<u16>())?)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

/// The four bytes at `at`, little-endian.
#[must_use]
pub fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at.checked_add(size_of::<u32>())?)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
