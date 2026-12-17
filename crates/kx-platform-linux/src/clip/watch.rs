//! The watch: XFIXES tells each change of the selection's owner on the watch's own connection and thread
//! (`kx-clip-watch`), which reads the copy and tells its note, our own hidden copy as `Ours`. Dropping the run ends the
//! thread, waiting a bounded time.

use super::last::Last;
use super::link::{Ids, Loop, Stop, open, owner, window};
use super::read::{Reader, text};
use super::writer::token;
use super::{Table, app};
use crate::mounts::Mounts;
use crate::session::Server;
use crate::x11::X;
use kx_module_api::ports::{
    ClipConfig, ClipError, ClipNote, ClipRun, ClipWait, Clipboard, FileFact,
};
use kx_module_api::{Redacted, Secret, Zeroizing};
use kx_platform::clip::{Found, Kept, facts, gather, kept};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use x11rb::NONE;
use x11rb::connection::Connection as _;
use x11rb::protocol::Event;
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xproto::{EventMask, Window};

/// The watch thread's name.
const THREAD: &str = "kx-clip-watch";
/// The XFIXES version that tells selection changes.
const XFIXES: (u32, u32) = (1, 0);
/// The most bytes one character takes in UTF-8.
const PER_CHAR: u64 = 4;

/// Where a watch tells its notes.
type Tell = Box<dyn Fn(ClipNote) + Send>;

/// The Linux clipboard: it watches copies, checks copied paths and reads the text a take asks for.
#[derive(Debug)]
pub struct LinuxClipboard {
    /// True on X11, where the selection's owner is the app that copied.
    names_apps: bool,
}

impl LinuxClipboard {
    /// The clipboard of a session on `server`; each watch and read connects on its own.
    #[must_use]
    pub fn new(server: Server) -> Self {
        Self {
            names_apps: server == Server::X11,
        }
    }
}

impl Clipboard for LinuxClipboard {
    fn watch(&self, cfg: ClipConfig, tell: Tell) -> Result<Box<dyn ClipRun>, ClipError> {
        let (x, ids, t) = open()?;
        let mask = SelectionEventMask::SET_SELECTION_OWNER
            | SelectionEventMask::SELECTION_WINDOW_DESTROY
            | SelectionEventMask::SELECTION_CLIENT_CLOSE;
        x.reply(x.conn.xfixes_query_version(XFIXES.0, XFIXES.1))
            .map_err(|_| ClipError::Refused)?;
        let win = window(&x, EventMask::NO_EVENT)?;
        let heard = x
            .conn
            .xfixes_select_selection_input(win, ids.selection, mask);
        x.done(heard).map_err(|_| ClipError::Refused)?;
        let x = Arc::new(x);
        let watch = Watch {
            x: Arc::clone(&x),
            ids,
            t,
            cfg,
            tell,
            names_apps: self.names_apps,
            later: RefCell::default(),
            last: RefCell::default(),
        };
        let run = Loop::start(THREAD, (x, win, t), move |stop| watch.run(stop))?;
        Ok(Box::new(run))
    }

    /// Looks at no path on a disk another machine or a program serves.
    fn files(&self, paths: &Redacted<Vec<PathBuf>>) -> Vec<FileFact> {
        // Without the list nothing says which paths are safe to touch, so none is.
        let mounts = Mounts::now();
        let away = |p: &PathBuf| mounts.as_ref().is_none_or(|m| m.away(p));
        let near: Vec<PathBuf> = paths
            .expose()
            .iter()
            .filter(|p| !away(p))
            .cloned()
            .collect();
        let mut looked = facts(&Redacted::new(near)).into_iter();
        let fact = |p: &PathBuf| {
            if away(p) {
                FileFact::Unchecked
            } else {
                looked.next().unwrap_or(FileFact::Unchecked)
            }
        };
        paths.expose().iter().map(fact).collect()
    }

    fn text(&self, _: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        read_text(max_chars, false)
    }

    fn unmarked_text(&self, _: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        read_text(max_chars, true)
    }
}

/// The clipboard's text, refused past `max_chars`; with `unmarked`, only when no private mark but our own is on it.
fn read_text(max_chars: usize, unmarked: bool) -> Result<Option<Secret>, ClipError> {
    let (x, ids, t) = open()?;
    if owner(&x, &ids)? == NONE {
        return Ok(None);
    }
    let later = RefCell::default();
    let cap = u64::try_from(max_chars).map_or(u64::MAX, |n| n.saturating_mul(PER_CHAR));
    let reader = Reader::new(&x, &ids, t, &later, cap)?;
    let held = reader.targets().ok_or(ClipError::Busy)?;
    let private = || {
        let lent = held.contains(&ids.lent);
        lent || (!reader.ours(&held, token()) && reader.marked(&held))
    };
    if unmarked && private() {
        return Err(ClipError::Marked);
    }
    let Some(id) = ids.formats.text(&held) else {
        return Ok(None);
    };
    let size = reader.size(id).ok_or(ClipError::Io)?;
    if size > cap {
        return Err(ClipError::TooLong);
    }
    let taken = reader.take(id, size);
    if reader.over().is_some() {
        return Err(ClipError::TooLong);
    }
    let bytes = Zeroizing::new(taken.ok_or(ClipError::Io)?);
    let Some(text) = text(&bytes).map(Zeroizing::new) else {
        return Ok(None);
    };
    if text.chars().count() > max_chars {
        return Err(ClipError::TooLong);
    }
    Ok(Some(Redacted::new(text)))
}

/// A running watch's thread.
struct Watch {
    x: Arc<X>,
    ids: Ids,
    t: &'static Table,
    cfg: ClipConfig,
    tell: Tell,
    names_apps: bool,
    /// The events a read met that were not for it.
    later: RefCell<VecDeque<Event>>,
    last: RefCell<Last>,
}

impl Watch {
    /// Tells a note at each change until `stop` is set or the server goes.
    fn run(&self, stop: &Stop) {
        while let Some(event) = self.next() {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            if let Event::XfixesSelectionNotify(e) = event
                && !self.changed_again()
            {
                let note = self.note(e.owner);
                if !self.kept_on(&note) {
                    (self.tell)(note);
                }
            }
        }
        tracing::warn!("the clipboard watch lost the X server");
    }

    /// The next event, one a read kept first.
    fn next(&self) -> Option<Event> {
        let kept = self.later.borrow_mut().pop_front();
        kept.or_else(|| self.x.conn.wait_for_event().ok())
    }

    /// True when another change already waits, so only the newest copy, the one still there, is read.
    fn changed_again(&self) -> bool {
        let later = self.later.borrow();
        later
            .iter()
            .any(|e| matches!(e, Event::XfixesSelectionNotify(_)))
    }

    /// True when `note` tells the last copy again in fewer kinds, as GNOME keeps one after its app closed. A clear or an
    /// unread copy comes with that, so neither makes the next one new.
    fn kept_on(&self, note: &ClipNote) -> bool {
        let mut last = self.last.borrow_mut();
        match note {
            ClipNote::Copied { parts, .. } => return last.holds(parts),
            ClipNote::Cleared { .. } | ClipNote::Busy => {}
            ClipNote::Ours | ClipNote::Marked { .. } | ClipNote::TooBig { .. } => last.forget(),
        }
        false
    }

    /// What the selection `owner` holds now.
    fn note(&self, owner: Window) -> ClipNote {
        let app = || self.names_apps.then(|| app::of(&self.x, owner)).flatten();
        if owner == NONE {
            return ClipNote::Cleared { app: None };
        }
        let cap = self.cfg.max_bytes;
        let Ok(r) = Reader::new(&self.x, &self.ids, self.t, &self.later, cap) else {
            return ClipNote::Busy;
        };
        let Some(held) = r.targets() else {
            return ClipNote::Busy;
        };
        let ours = r.ours(&held, token());
        match kept(ours, !ours && r.marked(&held)) {
            Some(Kept::Ours) => return ClipNote::Ours,
            Some(Kept::Marked) => return ClipNote::Marked { app: app() },
            None => {}
        }
        let wants = self.ids.formats.pick(&held);
        let found = gather(&wants, cap, |id| r.size(id), |want| r.part(want));
        match (found, r.over()) {
            (Err(bytes), _) | (Ok(_), Some(bytes)) => ClipNote::TooBig { app: app(), bytes },
            (Ok(Found { parts, blanked }), None) if parts.is_empty() && blanked => {
                ClipNote::Cleared { app: app() }
            }
            (Ok(Found { parts, .. }), None) => ClipNote::Copied { parts, app: app() },
        }
    }
}
