//! The files of a run: the program, read only when nothing runs it, and the copy that becomes it, held alone from its
//! first byte until it is flushed and moved over the program in one step, or deleted if dropped before.

use super::code::failed;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{
    DELETE, FILE_DISPOSITION_INFO, FILE_FLAG_OPEN_REPARSE_POINT, FILE_RENAME_INFO, FILE_SHARE_NONE,
    FILE_SHARE_READ, FILE_WRITE_DATA, FileDispositionInfo, FileRenameInfo,
    SetFileInformationByHandle,
};
use windows::core::Result;

/// How a file of the run is opened: never through a link, with the right to delete it.
fn options(access: u32, share: u32) -> OpenOptions {
    let mut o = OpenOptions::new();
    o.read(true)
        .access_mode(access | DELETE.0)
        .share_mode(share);
    o.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
    o
}

/// All of `file`'s bytes from its start, refused past `most`.
fn read_all(mut file: &File, most: u64) -> Result<Vec<u8>> {
    let size = file.metadata()?.len();
    if size > most {
        return Err(failed());
    }
    file.seek(SeekFrom::Start(0))?;
    let mut out = Vec::with_capacity(usize::try_from(size).map_err(|_| failed())?);
    file.take(most).read_to_end(&mut out)?;
    Ok(out)
}

/// The program at `path`, read only while nothing runs it: the right to write it, asked though never used, is refused
/// while Windows runs it. At most `most` bytes.
///
/// # Errors
/// Windows' refusal: the program is missing, running, or too large.
pub fn read_program(path: &Path, most: u64) -> Result<Vec<u8>> {
    let file = options(GENERIC_READ.0 | FILE_WRITE_DATA.0, FILE_SHARE_READ.0).open(path)?;
    read_all(&file, most)
}

/// The copy, held alone from its first byte; deleted when dropped before it takes the program's place.
#[derive(Debug)]
pub struct Held {
    file: File,
    path: PathBuf,
    placed: bool,
}

impl Held {
    /// A new file at `path` holding `bytes`; one there already is refused, a link too.
    ///
    /// # Errors
    /// Windows' refusal; a file begun is deleted.
    pub fn write(path: &Path, bytes: &[u8]) -> Result<Self> {
        let mut o = options(GENERIC_READ.0 | GENERIC_WRITE.0, FILE_SHARE_NONE.0);
        let mut held = Self {
            file: o.write(true).create_new(true).open(path)?,
            path: path.to_path_buf(),
            placed: false,
        };
        held.file.write_all(bytes)?;
        Ok(held)
    }

    /// Its handle, for Windows' signer and check.
    pub(super) fn handle(&self) -> HANDLE {
        HANDLE(self.file.as_raw_handle())
    }

    /// Its path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Its bytes as they stand, at most `most`.
    ///
    /// # Errors
    /// Windows' refusal.
    pub fn read(&self, most: u64) -> Result<Vec<u8>> {
        read_all(&self.file, most)
    }

    /// Writes it through to the disk, then moves it over `program` in one step.
    ///
    /// # Errors
    /// Windows' refusal, as while the program runs; the copy is then deleted and the program stays.
    #[allow(unsafe_code, reason = "Renames our own held file through its handle.")]
    pub fn place(mut self, program: &Path) -> Result<()> {
        self.file.sync_all()?;
        let name: Vec<u16> = program.as_os_str().encode_wide().collect();
        let bytes = std::mem::size_of_val(name.as_slice());
        let head = std::mem::offset_of!(FILE_RENAME_INFO, FileName);
        let words = (head + bytes + size_of::<u16>()).div_ceil(size_of::<u64>());
        let mut info = vec![0u64; words];
        let size = u32::try_from(std::mem::size_of_val(info.as_slice())).map_err(|_| failed())?;
        let at = info.as_mut_ptr().cast::<FILE_RENAME_INFO>();
        // SAFETY: `info` is aligned and holds the head and the name with its ending null; it outlives the call.
        unsafe {
            (*at).Anonymous.ReplaceIfExists = true;
            (*at).FileNameLength = u32::try_from(bytes).map_err(|_| failed())?;
            let to = (&raw mut (*at).FileName).cast::<u16>();
            std::ptr::copy_nonoverlapping(name.as_ptr(), to, name.len());
            SetFileInformationByHandle(self.handle(), FileRenameInfo, at.cast(), size)?;
        }
        self.placed = true;
        Ok(())
    }

    /// Changes the byte at `at` to `byte`, as an attacker would.
    ///
    /// # Errors
    /// Windows' refusal.
    #[cfg(test)]
    pub fn change(&mut self, at: u64, byte: u8) -> Result<()> {
        self.file.seek(SeekFrom::Start(at))?;
        Ok(self.file.write_all(&[byte])?)
    }
}

impl Drop for Held {
    #[allow(
        unsafe_code,
        reason = "Marks our own unplaced file for deletion before it closes."
    )]
    fn drop(&mut self) {
        if self.placed {
            return;
        }
        let gone = FILE_DISPOSITION_INFO { DeleteFile: true };
        let size = u32::try_from(size_of::<FILE_DISPOSITION_INFO>()).unwrap_or_default();
        let at = (&raw const gone).cast();
        // SAFETY: the handle is ours with the right to delete; the file goes as it closes after this.
        let _ = unsafe { SetFileInformationByHandle(self.handle(), FileDispositionInfo, at, size) };
    }
}
