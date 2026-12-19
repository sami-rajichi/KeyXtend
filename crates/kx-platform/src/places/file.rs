//! A box's bytes on the real file system: read within a cap, and written through a temp file of its own that replaces
//! the box in one step, sweeping the old temp files of another process's crash.

use super::{Host, Rules, list, only, touch};
use kx_module_api::ports::{PlaceError, box_file};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The errors a read returns besides `TooLarge` and `Io`.
const READ: [PlaceError; 1] = [PlaceError::Missing];
/// Counts this process's writes, so each fills a temp file of its own.
static WRITES: AtomicU64 = AtomicU64::new(0);

/// The bytes of `file`, refused over `cap` before it is opened.
pub(super) fn read(host: &impl Host, file: &Path, cap: u64) -> Result<Vec<u8>, PlaceError> {
    touch();
    let fail = |e: io::Error| only(host.error(&e), &READ);
    // The facts are asked without read access, so a file over the cap is never opened for reading.
    let facts = fs::metadata(file).map_err(fail)?;
    // A pipe would hold its reader until someone wrote to it.
    if !facts.is_file() {
        return Err(PlaceError::Io);
    }
    let size = facts.len();
    if size > cap {
        return Err(PlaceError::TooLarge);
    }
    let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
    let opened = File::open(file).map_err(fail)?;
    // A file that grew since is read one byte past the cap at most, and refused.
    let read = opened.take(cap.saturating_add(1)).read_to_end(&mut bytes);
    read.map_err(fail)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > cap {
        return Err(PlaceError::TooLarge);
    }
    Ok(bytes)
}

/// When `file` was last written, in ms since the Unix epoch; `None` when it is gone or the system does not tell.
pub(super) fn modified(file: &Path) -> Option<i64> {
    touch();
    Some(list::ms(fs::metadata(file).ok()?.modified().ok()?))
}

/// Writes `bytes` as the box in `folder`: to this write's own temp file, flushed, then renamed over the box in one
/// step, so a writer only ever puts its own whole file in place.
pub(super) fn write(folder: &Path, bytes: &[u8], rules: &Rules) -> io::Result<()> {
    touch();
    sweep(folder, rules);
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let temp = folder.join(rules.temp_name(process::id(), n));
    // No live process has this name, so a file under it is a crashed run's; it goes first, as a link when it is one.
    let _ = fs::remove_file(&temp);
    let wrote = fill(&temp, bytes).and_then(|()| fs::rename(&temp, folder.join(box_file())));
    if wrote.is_err() {
        // The old box was never touched; only the temp file goes.
        let _ = fs::remove_file(&temp);
    }
    settle(folder);
    wrote
}

/// Puts the rename itself on the disk, so a stick pulled out right after holds the new box; Windows needs no ask.
fn settle(folder: &Path) {
    #[cfg(unix)]
    let _ = File::open(folder).and_then(|folder| folder.sync_all());
    #[cfg(not(unix))]
    let _ = folder;
}

/// Writes `bytes` to the new file `temp` and flushes them to the disk.
fn fill(temp: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(temp)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Deletes the temp files a crash left in `folder`: another process's, older than the rules allow, never this one's.
fn sweep(folder: &Path, rules: &Rules) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let (me, limit) = (process::id(), Duration::from_secs(rules.temp_stale_s));
    for entry in entries.filter_map(Result::ok) {
        let owner = entry.file_name().to_str().and_then(|n| rules.temp_owner(n));
        if owner.is_none_or(|pid| pid == me) {
            continue;
        }
        let facts = entry.metadata().ok().filter(Metadata::is_file);
        let age = facts.and_then(|m| m.modified().ok()?.elapsed().ok());
        if age.is_some_and(|age| age > limit) {
            let _ = fs::remove_file(entry.path());
        }
    }
}
