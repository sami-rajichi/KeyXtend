//! The Unix side of word packs (ADR-0032), for Linux and macOS alike: each pack file opened for reading and mapped
//! read-only. The folder order, the name and the size rules are `kx_platform::packs`'.

use kx_module_api::ports::{PackError, PackView};
use kx_platform::packs::{DiskPacks, PackDisk};
use rustix::fs::OFlags;
use rustix::mm::{MapFlags, ProtFlags, mmap, munmap};
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::ptr::{self, NonNull};

/// The word packs on Linux and macOS: `<iso>.kxw` in each folder, the first folder first, mapped read-only.
pub type UnixWordPacks = DiskPacks<UnixPackDisk>;

/// The system calls behind `UnixWordPacks`. Unix keeps no writer out of a mapped file, so a pack must only ever be
/// replaced whole, by a rename, as package managers do; its readers check every offset.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnixPackDisk;

/// One mapped pack, unmapped once when dropped; the map outlives its file's handle.
pub struct UnixPackView {
    at: NonNull<c_void>,
    len: usize,
}

// SAFETY: the map is process-wide read-only memory; any thread may read or unmap it.
#[allow(unsafe_code, reason = "A mapped view may move between threads.")]
unsafe impl Send for UnixPackView {}
// SAFETY: shared references only read the bytes; only the owner's drop unmaps them.
#[allow(unsafe_code, reason = "A read-only view is shared.")]
unsafe impl Sync for UnixPackView {}

impl PackView for UnixPackView {
    #[allow(unsafe_code, reason = "Reads the mapped file.")]
    fn bytes(&self) -> &[u8] {
        // SAFETY: `at` maps `len` readable bytes of a private map until `self` drops, and nothing here writes to them.
        unsafe { std::slice::from_raw_parts(self.at.as_ptr().cast::<u8>(), self.len) }
    }
}

impl Drop for UnixPackView {
    #[allow(unsafe_code, reason = "Unmaps the view we own.")]
    fn drop(&mut self) {
        // SAFETY: unmaps, once, the map `map` made; no slice of it outlives `self`.
        let _ = unsafe { munmap(self.at.as_ptr(), self.len) };
    }
}

impl PackDisk for UnixPackDisk {
    type File = File;
    type View = UnixPackView;

    fn open(&self, path: &Path) -> Result<Option<(File, u64)>, PackError> {
        // Without `NONBLOCK` a pipe in a pack's place would hold the opener until someone wrote to it.
        let flags = OFlags::NONBLOCK.bits().cast_signed();
        let file = match OpenOptions::new().read(true).custom_flags(flags).open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(PackError::Unreadable),
        };
        let meta = file.metadata().map_err(|_| PackError::Unreadable)?;
        if !meta.is_file() {
            return Err(PackError::Unreadable);
        }
        Ok(Some((file, meta.len())))
    }

    #[allow(unsafe_code, reason = "Maps a file of ours.")]
    fn map(&self, file: File, len: usize) -> Result<UnixPackView, PackError> {
        let (read, private) = (ProtFlags::READ, MapFlags::PRIVATE);
        // SAFETY: a new map wherever the kernel likes, so it replaces none of ours; `len` is checked to be above zero.
        let at = unsafe { mmap(ptr::null_mut(), len, read, private, &file, 0) };
        let at = at.ok().and_then(NonNull::new);
        let at = at.ok_or(PackError::Unreadable)?;
        Ok(UnixPackView { at, len })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::{MAX_PACK_BYTES, WordPacks, pack_file};
    use kx_test_support::tempdir::TempDir;
    use std::fs;

    /// A pack's length in the tests: more than one page, and not a whole number of them.
    const LEN: usize = 10_000;

    /// Bytes that differ from one place to the next.
    fn sample() -> Vec<u8> {
        (0..LEN).map(|i| u8::try_from(i % 251).unwrap()).collect()
    }

    /// The packs in `dir` alone.
    fn packs(dir: &Path) -> UnixWordPacks {
        UnixWordPacks::new(UnixPackDisk, vec![dir.to_path_buf()])
    }

    #[test]
    fn a_pack_s_bytes_come_back_whole_on_any_thread_after_its_file_is_replaced() {
        let dir = TempDir::new("unix-packs").unwrap();
        let path = dir.path().join(pack_file("en").unwrap());
        fs::write(&path, sample()).unwrap();
        let view = packs(dir.path()).open("en").unwrap().unwrap();
        let next = dir.path().join("next");
        fs::write(&next, b"another").unwrap();
        fs::rename(&next, &path).unwrap();
        let bytes = std::thread::spawn(move || view.bytes().to_vec());
        assert_eq!(bytes.join().unwrap(), sample());
    }

    #[test]
    fn a_missing_pack_is_none_and_the_next_folder_is_asked() {
        let dir = TempDir::new("unix-packs-none").unwrap();
        fs::write(dir.path().join(pack_file("en").unwrap()), sample()).unwrap();
        let dirs = vec![dir.path().join("gone"), dir.path().to_path_buf()];
        let packs = UnixWordPacks::new(UnixPackDisk, dirs);
        assert!(packs.open("en").unwrap().is_some());
        assert!(packs.open("fr").unwrap().is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_pipe_in_a_pack_s_place_is_refused_at_once() {
        use rustix::fs::{CWD, FileType, Mode, mknodat};
        let dir = TempDir::new("unix-packs-pipe").unwrap();
        let at = dir.path().join(pack_file("en").unwrap());
        mknodat(CWD, at, FileType::Fifo, Mode::RUSR, 0).unwrap();
        let refused = packs(dir.path()).open("en");
        assert_eq!(refused.err(), Some(PackError::Unreadable));
    }

    #[test]
    fn an_empty_pack_a_folder_and_one_too_large_are_unreadable() {
        let dir = TempDir::new("unix-packs-bad").unwrap();
        let at = |iso: &str| dir.path().join(pack_file(iso).unwrap());
        fs::write(at("en"), b"").unwrap();
        fs::create_dir(at("fr")).unwrap();
        let huge = File::create(at("ar")).unwrap();
        huge.set_len(MAX_PACK_BYTES + 1).unwrap();
        for iso in ["en", "fr", "ar"] {
            let refused = packs(dir.path()).open(iso);
            assert_eq!(refused.err(), Some(PackError::Unreadable), "{iso}");
        }
    }
}
