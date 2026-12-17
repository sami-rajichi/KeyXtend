//! The writer: it owns the selection through a hidden window and answers for it on its own thread (`kx-clip-owner`),
//! which lives as long as the writer, as X11 keeps no copy of its own.

use super::link::{Loop, open, window};
use super::offer::{Write, offer};
use super::serve::Copy;
use super::{TABLE, Table};
use crate::x11::lock;
use kx_module_api::ports::{ClipError, ClipPart, ClipWait, ClipboardWriter};
use kx_platform::clip::fresh;
use std::sync::{Arc, LazyLock, Mutex};
use x11rb::protocol::xproto::EventMask;

/// The answering thread's name.
const THREAD: &str = "kx-clip-owner";

/// This run's token, random bytes of the table's length, the same for the whole run and never logged (ADR-0073);
/// `None` without random bytes, so our copies then read as marked.
static TOKEN: LazyLock<Option<Vec<u8>>> =
    LazyLock::new(|| TABLE.as_ref().and_then(|t| fresh(t.marks.own_bytes)));

/// This run's token.
pub(super) fn token() -> Option<&'static [u8]> {
    TOKEN.as_deref()
}

/// Sets the Linux clipboard; a write carries this run's token and asks to be left out of histories, but a kept one.
#[derive(Default)]
pub struct LinuxClipboardWriter(Mutex<Option<Owner>>);

/// The copy and the thread that answers for it; made at the first write.
struct Owner {
    copy: Arc<Copy>,
    /// Ends the thread when the writer drops.
    _answers: Loop,
}

impl Owner {
    /// Connects and starts answering.
    fn start() -> Result<Self, ClipError> {
        let (x, ids, t) = open()?;
        let win = window(&x, EventMask::NO_EVENT)?;
        let x = Arc::new(x);
        let copy = Arc::new(Copy::new(Arc::clone(&x), ids, t, win));
        let served = Arc::clone(&copy);
        let answers = Loop::start(THREAD, (x, win, t), move |stop| served.serve(stop))?;
        Ok(Self {
            copy,
            _answers: answers,
        })
    }
}

impl LinuxClipboardWriter {
    /// Sets the clipboard to `parts` with the marks of a `kind` write, on a new connection when the last broke.
    fn put(&self, parts: &[ClipPart], kind: Write) -> Result<(), ClipError> {
        let t: &Table = TABLE.as_ref().ok_or(ClipError::Refused)?;
        let all = offer(t, parts, kind, token()).ok_or(ClipError::Io)?;
        let mut kept = lock(&self.0);
        if kept.as_ref().is_some_and(|o| o.copy.x.broken()) {
            *kept = None;
        }
        let owner = match kept.take() {
            Some(owner) => owner,
            None => Owner::start()?,
        };
        kept.insert(owner).copy.put(all)
    }
}

impl ClipboardWriter for LinuxClipboardWriter {
    fn write(&self, parts: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Hidden)
    }

    fn write_lent(&self, parts: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Lent)
    }

    fn write_kept(&self, parts: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        self.put(parts, Write::Kept)
    }
}
