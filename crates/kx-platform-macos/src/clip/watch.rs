//! The watch: macOS tells no one of a copy, so its own thread (`kx-clip-watch`) looks at the pasteboard's change count,
//! lets a new copy settle, reads it and tells its note. Dropping the run ends the thread at its next wait.

use super::board::{Board, Place};
use super::read::Reader;
use super::{TABLE, Table};
use crate::volumes::Disks;
use kx_module_api::ports::{
    ClipConfig, ClipError, ClipNote, ClipRun, ClipWait, Clipboard, FileFact,
};
use kx_module_api::{Redacted, Secret, Zeroizing};
use kx_platform::clip::{Formats, capped, facts_near, most_bytes};
use objc2::rc::autoreleasepool;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

/// The watch thread's name.
const THREAD: &str = "kx-clip-watch";

/// Where a watch tells its notes.
type Tell = Box<dyn Fn(ClipNote) + Send>;

/// The Mac's clipboard: it watches copies, checks copied paths and reads the text a take asks for.
#[derive(Clone, Debug, Default)]
pub struct MacClipboard(pub(super) Place);

impl MacClipboard {
    /// The system's clipboard.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The clipboard's text, refused past `max_chars`; with `unmarked`, only when no private mark but our own is there.
    fn read(
        &self,
        wait: ClipWait,
        max_chars: usize,
        unmarked: bool,
    ) -> Result<Option<Secret>, ClipError> {
        let (t, formats) = tables()?;
        autoreleasepool(|_| {
            let board = Board::open(&self.0, wait)?;
            let copy = Reader::new(&board, t);
            if unmarked && copy.private() {
                return Err(ClipError::Marked);
            }
            let Some(id) = copy.text(&formats) else {
                return Ok(None);
            };
            if copy.size(id).ok_or(ClipError::Io)? > most_bytes(max_chars) {
                return Err(ClipError::TooLong);
            }
            let bytes = Zeroizing::new(copy.take(id).unwrap_or_default());
            capped(&bytes, max_chars)
        })
    }
}

impl Clipboard for MacClipboard {
    fn watch(&self, cfg: ClipConfig, tell: Tell) -> Result<Box<dyn ClipRun>, ClipError> {
        let (t, formats) = tables()?;
        let seen = autoreleasepool(|_| Board::open(&self.0, cfg.wait).map(|b| b.count()))?;
        let (stop, stopped) = channel();
        let watch = Watch {
            place: self.0.clone(),
            t,
            formats,
            cfg,
            tell,
            stopped,
        };
        let named = thread::Builder::new().name(THREAD.to_owned());
        let started = named.spawn(move || watch.run(seen));
        started.map_err(|_| ClipError::Refused)?;
        Ok(Box::new(Run(stop)))
    }

    /// Looks at no path on a disk another machine serves.
    fn files(&self, paths: &Redacted<Vec<PathBuf>>) -> Vec<FileFact> {
        // Without the list nothing says which paths are safe to touch, so none is.
        let disks = Disks::now();
        facts_near(paths, |p| disks.as_ref().is_none_or(|d| d.away(p)))
    }

    fn text(&self, wait: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        self.read(wait, max_chars, false)
    }

    fn unmarked_text(&self, wait: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        self.read(wait, max_chars, true)
    }
}

/// The shipped table and what it reads a copy from.
fn tables() -> Result<(&'static Table, Formats), ClipError> {
    let read = TABLE.as_ref().and_then(|t| Some((t, t.types.formats()?)));
    read.ok_or(ClipError::Refused)
}

/// A running watch; the thread ends once this end of its line is gone.
struct Run(#[expect(dead_code, reason = "Only its drop is heard.")] Sender<()>);

impl ClipRun for Run {}

/// A running watch's thread.
struct Watch {
    place: Place,
    t: &'static Table,
    formats: Formats,
    cfg: ClipConfig,
    tell: Tell,
    stopped: Receiver<()>,
}

impl Watch {
    /// Tells a note at each change past count `seen` until the run drops.
    fn run(&self, mut seen: isize) {
        while self.waits(self.t.watch.poll()) {
            let changed = autoreleasepool(|_| self.count().is_some_and(|now| now != seen));
            if !changed {
                continue;
            }
            if !self.waits(self.t.watch.settle()) {
                return;
            }
            if let Some((count, note)) = autoreleasepool(|_| self.look()) {
                seen = count;
                (self.tell)(note);
            }
        }
    }

    /// Waits for `time`; false once the run dropped.
    fn waits(&self, time: Duration) -> bool {
        self.stopped.recv_timeout(time) == Err(RecvTimeoutError::Timeout)
    }

    /// The change count; `None` while a write or a take of ours holds the pasteboard.
    fn count(&self) -> Option<isize> {
        Board::open(&self.place, self.cfg.wait)
            .ok()
            .map(|b| b.count())
    }

    /// The copy now and its count; `None` when another one came meanwhile, which the next look then reads.
    fn look(&self) -> Option<(isize, ClipNote)> {
        let board = Board::open(&self.place, self.cfg.wait).ok()?;
        let count = board.count();
        let note = Reader::new(&board, self.t).note(&self.formats, self.cfg.max_bytes);
        (board.count() == count).then_some((count, note))
    }
}

#[cfg(test)]
mod tests;
