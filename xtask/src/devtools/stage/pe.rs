//! The library names a Windows program or library imports, read from its PE headers without running it.

use std::path::Path;

use super::StageError;
use crate::devtools::uiaccess::pe::{Image, u32_at};
use crate::devtools::{DevError, paths};

/// The extension of Windows libraries, which Qt's plugins are too.
pub(super) const LIB_EXT: &str = "dll";
/// A delay-load descriptor flag: its places are relative to the image, as every current linker writes them.
const RVA_FLAG: u32 = 1;

/// One table of imported library names: its data directory, descriptor length, name place and flags place.
struct Table {
    index: usize,
    len: usize,
    name_at: usize,
    flags_at: Option<usize>,
}

/// The import table and the delay-load import table.
const IMPORTS: Table = Table {
    index: 1,
    len: 20,
    name_at: 12,
    flags_at: None,
};
const DELAYED: Table = Table {
    index: 13,
    len: 32,
    name_at: 4,
    flags_at: Some(0),
};

/// The names `bytes` imports, then those it delay-loads; `None` when it is not a well-formed image.
pub(crate) fn imports(bytes: &[u8]) -> Option<Vec<String>> {
    names(bytes, &[&IMPORTS, &DELAYED])
}

/// The names `bytes` imports, which Windows loads before its first line; `None` when it is not a well-formed image.
pub(crate) fn direct(bytes: &[u8]) -> Option<Vec<String>> {
    names(bytes, &[&IMPORTS])
}

/// The names each of `tables` in `bytes` lists, in order.
fn names(bytes: &[u8], tables: &[&Table]) -> Option<Vec<String>> {
    let image = Image::read(bytes)?;
    let mut names = Vec::new();
    for table in tables {
        table.names(bytes, &image, &mut names)?;
    }
    Some(names)
}

impl Table {
    /// Adds the names of this table's descriptors in `image`, read from `bytes`, which end with an all-zero one.
    fn names(&self, bytes: &[u8], image: &Image<'_>, names: &mut Vec<String>) -> Option<()> {
        let rva = image.part(self.index)?.at;
        if rva == 0 {
            return Some(());
        }
        let mut at = image.place(rva)?;
        loop {
            let desc = bytes.get(at..at.checked_add(self.len)?)?;
            if desc.iter().all(|b| *b == 0) {
                return Some(());
            }
            if let Some(flags_at) = self.flags_at
                && u32_at(desc, flags_at)? & RVA_FLAG == 0
            {
                return None;
            }
            names.push(text_at(bytes, image.place(u32_at(desc, self.name_at)?)?)?);
            at += self.len;
        }
    }
}

/// The NUL-ended text at `at`; a name with no end is malformed.
fn text_at(bytes: &[u8], at: usize) -> Option<String> {
    let rest = bytes.get(at..)?;
    let end = rest.iter().position(|b| *b == 0)?;
    Some(String::from_utf8_lossy(&rest[..end]).into_owned())
}

/// The smallest well-formed 64-bit image: no sections and no data directories, so it imports nothing.
#[cfg(test)]
pub(crate) fn bare_image() -> Vec<u8> {
    use crate::devtools::uiaccess::pe::{COFF_LEN, DIRS_AT_64, DOS_MAGIC, PE_AT, PE_MAGIC, PE64};
    let pe = PE_AT + size_of::<u32>();
    let opt = pe + PE_MAGIC.len() + COFF_LEN;
    let mut b = vec![0u8; opt + DIRS_AT_64];
    b[..DOS_MAGIC.len()].copy_from_slice(DOS_MAGIC);
    let at = u32::try_from(pe).expect("the header is small");
    b[PE_AT..pe].copy_from_slice(&at.to_le_bytes());
    b[pe..pe + PE_MAGIC.len()].copy_from_slice(PE_MAGIC);
    b[opt..opt + size_of::<u16>()].copy_from_slice(&PE64.to_le_bytes());
    b
}

/// True if `path` has the Windows library extension, in any letter case.
pub(super) fn is_lib(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(LIB_EXT))
}

/// The library names the file at `path` imports.
pub(crate) fn read(path: &Path) -> Result<Vec<String>, DevError> {
    let bytes = std::fs::read(path)?;
    imports(&bytes).ok_or_else(|| StageError::BadPe(paths::text(path)).into())
}

#[cfg(test)]
mod tests;
