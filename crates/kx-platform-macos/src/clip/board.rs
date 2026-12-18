//! One pasteboard (`NSPasteboard`), held by one of our threads at a time, as it is not safe to use from two at once. All
//! our calls come from threads of our own, never the main one, as an app may take long to hand its copy over.

use super::offer::Item;
use kx_module_api::ports::{ClipError, ClipWait};
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::sel;
use objc2_app_kit::{
    NSPasteboard, NSPasteboardAccessBehavior, NSPasteboardContentsOptions, NSPasteboardItem,
    NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSData, NSString, NSURL};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

/// Held by the thread that uses a pasteboard.
static GATE: Mutex<()> = Mutex::new(());
/// What parts the URLs of several files, as none holds it.
const LINE: &str = "\n";

/// Which pasteboard: the system's own, or one by name, for tests.
#[derive(Clone, Debug, Default)]
pub(super) struct Place(Option<String>);

impl Place {
    /// The pasteboard called `name`.
    #[cfg(test)]
    pub(super) fn named(name: &str) -> Self {
        Self(Some(name.to_owned()))
    }
}

/// A pasteboard while one thread holds it.
pub(super) struct Board {
    board: Retained<NSPasteboard>,
    _held: MutexGuard<'static, ()>,
}

impl Board {
    /// The pasteboard `place` names, once no other thread of ours holds it.
    ///
    /// # Errors
    /// `Busy` past `wait.open_ms`, and `Refused` when the user keeps us off the clipboard.
    pub(super) fn open(place: &Place, wait: ClipWait) -> Result<Self, ClipError> {
        let held = hold(wait).ok_or(ClipError::Busy)?;
        let board = match &place.0 {
            Some(name) => NSPasteboard::pasteboardWithName(&NSString::from_str(name)),
            None => NSPasteboard::generalPasteboard(),
        };
        let board = Self { board, _held: held };
        if board.denied() {
            return Err(ClipError::Refused);
        }
        Ok(board)
    }

    /// True when the user denied us the clipboard in System Settings, which newer versions of macOS offer.
    fn denied(&self) -> bool {
        self.board.respondsToSelector(sel!(accessBehavior))
            && self.board.accessBehavior() == NSPasteboardAccessBehavior::AlwaysDeny
    }

    /// The count that moves at each copy and clear.
    pub(super) fn count(&self) -> isize {
        self.board.changeCount()
    }

    /// The types the copy is offered as, over all its items.
    pub(super) fn held(&self) -> Vec<String> {
        let types = self.board.types();
        let names = types.map(|t| t.to_vec()).unwrap_or_default();
        names.iter().map(ToString::to_string).collect()
    }

    /// The bytes of type `name`; the app that copied may make them only now.
    pub(super) fn data(&self, name: &str) -> Option<Retained<NSData>> {
        self.board.dataForType(&NSString::from_str(name))
    }

    /// The text of type `name` in each item, a line each, as a copy of files has one item a file.
    pub(super) fn lines(&self, name: &str) -> Option<Retained<NSData>> {
        let name = NSString::from_str(name);
        let items = self.board.pasteboardItems()?.to_vec();
        let each = items.iter().filter_map(|item| item.stringForType(&name));
        let lines: Vec<String> = each.map(|s| s.to_string()).collect();
        (!lines.is_empty()).then(|| NSData::from_vec(lines.join(LINE).into_bytes()))
    }

    /// Puts `items` in place of what is there; `near` keeps them off the user's other Apple devices.
    ///
    /// # Errors
    /// `Io` when macOS does not take them.
    pub(super) fn put(&self, items: &[Item], near: bool) -> Result<(), ClipError> {
        let made: Option<Vec<_>> = items.iter().map(made).collect();
        let made = made.ok_or(ClipError::Io)?;
        if near {
            let here = NSPasteboardContentsOptions::CurrentHostOnly;
            self.board.prepareForNewContentsWithOptions(here);
        } else {
            self.board.clearContents();
        }
        let done = made.is_empty()
            || self
                .board
                .writeObjects(&NSArray::from_retained_slice(&made));
        done.then_some(()).ok_or(ClipError::Io)
    }
}

/// The gate, tried as often as `wait` says; `None` past its time.
fn hold(wait: ClipWait) -> Option<MutexGuard<'static, ()>> {
    let until = Instant::now() + Duration::from_millis(wait.open_ms.into());
    loop {
        match GATE.try_lock() {
            Ok(held) => return Some(held),
            Err(TryLockError::Poisoned(held)) => return Some(PoisonError::into_inner(held)),
            Err(TryLockError::WouldBlock) if Instant::now() >= until => return None,
            Err(TryLockError::WouldBlock) => {
                thread::sleep(Duration::from_millis(wait.poll_ms.into()));
            }
        }
    }
}

/// An item of the system's with every type of `item`; `None` when it refuses one.
fn made(item: &Item) -> Option<Retained<ProtocolObject<dyn NSPasteboardWriting>>> {
    let new = NSPasteboardItem::new();
    let all = item.iter().all(|(name, bytes)| {
        new.setData_forType(&NSData::with_bytes(bytes), &NSString::from_str(name))
    });
    all.then(|| ProtocolObject::from_retained(new))
}

/// The URL of the file or folder at `path`.
pub(super) fn url(path: &Path) -> Option<String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?));
    Some(url.absoluteString()?.to_string())
}

/// The files that `lines` of URLs name on this Mac; Finder names a file by its number, which only the disk can turn
/// into a path, and a file gone since has none.
pub(super) fn paths(lines: &[u8]) -> Vec<PathBuf> {
    let lines = String::from_utf8_lossy(lines);
    let path = |line: &str| {
        let url = NSURL::URLWithString(&NSString::from_str(line))?;
        let path = url.isFileURL().then(|| url.filePathURL())??.path()?;
        Some(PathBuf::from(path.to_string()))
    };
    lines.lines().filter_map(path).collect()
}
