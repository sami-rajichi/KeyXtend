//! The watch over Wayland's data control (ADR-0098): its own connection and thread (`kx-clip-wl-watch`) hear each new
//! copy, read it and tell its note, our own hidden copy as `Ours`. Dropping the run wakes the thread, which ends once a
//! read under way is done.

use super::super::last::Last;
use super::super::mimes::Mimes;
use super::super::watch::here;
use super::super::{TABLE, Table};
use super::held;
use super::link::Link;
use super::look::{Look, now_text};
use kx_module_api::ports::{
    ClipConfig, ClipError, ClipNote, ClipRun, ClipWait, Clipboard, FileFact,
};
use kx_module_api::{Redacted, Secret};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::thread;

/// The watch thread's name.
const THREAD: &str = "kx-clip-wl-watch";

/// Where a watch tells its notes.
type Tell = Box<dyn Fn(ClipNote) + Send>;

/// The clipboard through Wayland's data control, where the compositor offers it.
#[derive(Debug, Default)]
pub struct WaylandClipboard;

/// A running watch: dropping its end of the wake pair wakes the thread, which then ends.
struct Run {
    _wake: UnixStream,
}

impl ClipRun for Run {}

impl Clipboard for WaylandClipboard {
    fn watch(&self, cfg: ClipConfig, tell: Tell) -> Result<Box<dyn ClipRun>, ClipError> {
        let t: &'static Table = TABLE.as_ref().ok_or(ClipError::Refused)?;
        let mimes = Mimes::of(t).ok_or(ClipError::Refused)?;
        let mut link = Link::open(t)?;
        // The copy there at the start is not a new one, as X11's watch hears only changes.
        link.state.fresh = false;
        let (wake, woken) = UnixStream::pair().map_err(|_| ClipError::Refused)?;
        let watch = move || run(link, &woken, &mimes, t, cfg, &tell);
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(watch)
            .map_err(|_| ClipError::Refused)?;
        Ok(Box::new(Run { _wake: wake }))
    }

    fn files(&self, paths: &Redacted<Vec<PathBuf>>) -> Vec<FileFact> {
        here(paths)
    }

    fn text(&self, _: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        now_text(max_chars, false)
    }

    fn unmarked_text(&self, _: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        now_text(max_chars, true)
    }

    fn empty(&self) -> bool {
        held() == Some(false)
    }
}

/// Tells a note at each new copy until the run drops or the compositor goes; only the newest of several is read.
fn run(
    mut link: Link,
    woken: &UnixStream,
    mimes: &Mimes,
    t: &'static Table,
    cfg: ClipConfig,
    tell: &Tell,
) {
    let mut last = Last::default();
    loop {
        match link.wait(woken.as_fd()) {
            Ok(false) => {}
            Ok(true) => return,
            Err(_) => break,
        }
        if link.state.gone {
            break;
        }
        if !std::mem::take(&mut link.state.fresh) {
            continue;
        }
        let note = link
            .state
            .now
            .as_ref()
            .map_or(ClipNote::Cleared { app: None }, |sel| {
                Look::new(&link, sel, mimes, t).note(cfg.max_bytes)
            });
        if !last.again(&note) {
            tell(note);
        }
    }
    tracing::warn!("the clipboard watch lost the compositor");
}
