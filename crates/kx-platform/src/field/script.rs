//! For the field watch's tests: scripted elements, a probe and a reader over them, and what a `tell` heard.

use super::{Probe, Reader, Tell};
use crate::lock;
use kx_module_api::Redacted;
use kx_module_api::ports::{FieldChange, FieldEnds, FieldError, FieldKind, FieldRead};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// A scripted element: whether it is ours, and its box, `None` when it does not say what it is.
pub(super) type El = (bool, Option<FieldChange>);

/// What a test heard from its watch's `tell`.
pub(super) type Heard = Arc<Mutex<Vec<FieldChange>>>;

/// A `tell`, and what it heard.
pub(super) fn hearing() -> (Tell, Heard) {
    let heard = Heard::default();
    let log = Arc::clone(&heard);
    (Box::new(move |change| lock(&log).push(change)), heard)
}

/// A box of `kind` with id `box_id`.
pub(super) fn change(kind: FieldKind, box_id: u64) -> FieldChange {
    FieldChange { kind, box_id }
}

/// An element of another app: a box of `kind` with id `box_id`.
pub(super) fn other(kind: FieldKind, box_id: u64) -> El {
    (false, Some(change(kind, box_id)))
}

/// One of our own elements.
pub(super) fn own(kind: FieldKind, box_id: u64) -> El {
    (true, Some(change(kind, box_id)))
}

/// An element of another app that does not say what it is.
pub(super) fn silent() -> El {
    (false, None)
}

/// A probe over scripted elements.
pub(super) struct Script;

impl Probe for Script {
    type El = El;

    fn ours(&self, el: &El) -> bool {
        el.0
    }

    fn change(&self, el: &El) -> Option<FieldChange> {
        el.1
    }
}

/// A desk whose system names one element, and how often it was asked for it and read.
pub(super) struct Desk {
    focus: Mutex<Result<El, FieldError>>,
    looks: AtomicUsize,
    reads: AtomicUsize,
}

impl Desk {
    /// A desk whose focus is `focus`.
    pub(super) fn on(focus: Result<El, FieldError>) -> Self {
        Self {
            focus: Mutex::new(focus),
            looks: AtomicUsize::new(0),
            reads: AtomicUsize::new(0),
        }
    }

    /// From now on the focus is `focus`.
    pub(super) fn put(&self, focus: Result<El, FieldError>) {
        *lock(&self.focus) = focus;
    }

    /// How often the system was asked for the focus.
    pub(super) fn looks(&self) -> usize {
        self.looks.load(Ordering::SeqCst)
    }

    /// How often a box was read.
    pub(super) fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }

    /// The kind a read of `el` finds, counting the read.
    fn read(&self, el: &El) -> FieldKind {
        self.reads.fetch_add(1, Ordering::SeqCst);
        el.1.map_or(FieldKind::Unknown, |c| c.kind)
    }
}

impl Probe for Desk {
    type El = El;

    fn ours(&self, el: &El) -> bool {
        Script.ours(el)
    }

    fn change(&self, el: &El) -> Option<FieldChange> {
        Script.change(el)
    }
}

impl Reader for Desk {
    fn focused(&self) -> Result<El, FieldError> {
        self.looks.fetch_add(1, Ordering::SeqCst);
        *lock(&self.focus)
    }

    fn before_cursor(&self, el: &El, max_words: u8, _: Instant) -> Result<FieldRead, FieldError> {
        let text = Some(Redacted::new(format!("{max_words} words")));
        Ok(FieldRead {
            kind: self.read(el),
            text,
        })
    }

    fn ends_with(&self, el: &El, text: &str, _: Instant) -> Result<FieldEnds, FieldError> {
        Ok(FieldEnds::new(self.read(el), Some(text == "ap")))
    }
}
