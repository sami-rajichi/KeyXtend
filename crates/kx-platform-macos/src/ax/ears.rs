//! When the focus or the caret moves on macOS: the workspace's notice of a new app in front, and that app's own notices.
//! Each only wakes a listener's thread, which then looks for itself, so no app is ever asked from the main thread.
#![allow(
    unsafe_code,
    reason = "The observer's calls have no binding here; each call says why it is sound."
)]

use super::element::Element;
use super::{SHIPPED, Table};
use crate::{front, mainloop};
use objc2_core_foundation::{
    CFRetained, CFRunLoop, CFRunLoopSource, CFString, CFType, kCFBooleanTrue, kCFRunLoopCommonModes,
};
use std::ffi::c_void;
use std::io;
use std::ptr::{NonNull, null_mut, without_provenance_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// The status of a call that worked (AXError.h).
const DONE: i32 = 0;

/// What an observer calls at each notice (AXUIElement.h, `AXObserverCallback`).
type Callback = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void);

// AXUIElement.h. An observer is a Core Foundation object of a type of its own.
#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXObserverCreate(pid: i32, hear: Callback, observer: *mut *mut CFType) -> i32;
    fn AXObserverAddNotification(
        observer: &CFType,
        element: &CFType,
        name: &CFString,
        context: *mut c_void,
    ) -> i32;
    fn AXObserverGetRunLoopSource(observer: &CFType) -> Option<NonNull<CFRunLoopSource>>;
}

/// Why a bell rang.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Rang {
    /// The focus may have moved.
    Focus,
    /// The caret moved in the app in front.
    Caret,
}

impl Rang {
    /// The context its notices carry, a mark that points at nothing.
    fn mark(self) -> *mut c_void {
        match self {
            Self::Focus => null_mut(),
            Self::Caret => without_provenance_mut(1),
        }
    }

    /// What the notice with context `mark` tells.
    fn of(mark: *mut c_void) -> Self {
        if mark.is_null() {
            Self::Focus
        } else {
            Self::Caret
        }
    }
}

/// Every listener's bell. A notice carries nothing to keep alive, so one that comes late finds no listener.
static BELLS: Mutex<Vec<Sender<Rang>>> = Mutex::new(Vec::new());

/// Tells every listener why its bell rings.
fn ring(why: Rang) {
    let mut bells = BELLS.lock().unwrap_or_else(PoisonError::into_inner);
    bells.retain(|bell| bell.send(why).is_ok());
}

/// Tells every listener that the focus may have moved.
pub(crate) fn wake() {
    ring(Rang::Focus);
}

/// The notice of an app in focus elsewhere; it runs on the main thread and only rings.
unsafe extern "C" fn heard(_: *mut c_void, _: *mut c_void, _: *mut c_void, mark: *mut c_void) {
    ring(Rang::of(mark));
}

/// A listener's thread; dropping it ends the thread at its next bell, which the drop rings.
pub(crate) struct Ears(Arc<AtomicBool>);

impl Ears {
    /// Starts thread `name`, which runs `moved` at the start, as for the focus, and each time a bell rings.
    ///
    /// # Errors
    /// The OS's own when the thread does not start.
    pub(crate) fn start(name: &str, moved: impl Fn(Rang) + Send + 'static) -> io::Result<Self> {
        let (bell, rings) = mpsc::channel();
        let over = Arc::new(AtomicBool::new(false));
        let ends = Arc::clone(&over);
        // The bell hangs before the thread looks, so no move between the two is missed.
        let mut bells = BELLS.lock().unwrap_or_else(PoisonError::into_inner);
        bells.push(bell);
        drop(bells);
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                let mut watched = None;
                let mut rang = vec![Rang::Focus];
                while !ends.load(Ordering::Acquire) {
                    follow(&mut watched);
                    rang.drain(..).for_each(&moved);
                    let Ok(first) = rings.recv() else {
                        break;
                    };
                    rang.push(first);
                    // One look answers every bell that rang for the same thing before it.
                    for why in rings.try_iter() {
                        if !rang.contains(&why) {
                            rang.push(why);
                        }
                    }
                }
            })?;
        Ok(Self(over))
    }
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
        wake();
    }
}

/// Hears the app in front from now on, when it is another than the one `watched`; an app that refuses, as before the
/// user gives the permission, is asked again at the next bell.
fn follow(watched: &mut Option<Observer>) {
    let Some(pid) = front::pid() else {
        return;
    };
    if watched.as_ref().is_some_and(|w| w.pid == pid) {
        return;
    }
    *watched = SHIPPED.as_ref().and_then(|t| Observer::on(t, pid));
}

/// One app's notices, which come on the main thread until it drops.
struct Observer {
    pid: i32,
    held: Option<Held>,
}

/// What keeps an app's notices coming: the observer, and its source in the main loop.
struct Held {
    source: CFRetained<CFRunLoopSource>,
    _object: CFRetained<CFType>,
}

// SAFETY: Core Foundation counts are safe on any thread, and the thread it is handed to is the only one that uses it.
unsafe impl Send for Held {}

impl Held {
    /// Takes the source out of the main loop, then lets both go.
    fn end(self) {
        if let Some(main) = CFRunLoop::main() {
            main.remove_source(Some(&self.source), modes());
        }
    }
}

impl Observer {
    /// Hears the app that runs as process `pid`, and asks it to tell its elements.
    fn on(t: &Table, pid: i32) -> Option<Self> {
        let app = Element::app(pid)?;
        let id = front::bundle(pid).unwrap_or_default();
        // SAFETY: the system sets the constant before any code runs and never changes it.
        if let Some(yes) = unsafe { kCFBooleanTrue } {
            t.wakes(&id).for_each(|name| app.set(name, yes));
        }
        let mut made = null_mut();
        // SAFETY: `heard` has the callback's shape and the out pointer names a live local.
        let code = unsafe { AXObserverCreate(pid, heard, &raw mut made) };
        let made = NonNull::new(made).filter(|_| code == DONE)?;
        // SAFETY: the call gave an object with one count that is ours.
        let object = unsafe { CFRetained::from_raw(made) };
        let ask = |name: &str, why: Rang| {
            let name = CFString::from_str(name);
            // SAFETY: every object is alive, and the context is a mark nobody reads through.
            let code =
                unsafe { AXObserverAddNotification(&object, app.object(), &name, why.mark()) };
            code == DONE
        };
        let names = t.notices.names.iter();
        if names.filter(|name| ask(name, Rang::Focus)).count() == 0 {
            return None;
        }
        // An app that tells no caret still tells its boxes.
        ask(&t.notices.caret, Rang::Caret);
        // SAFETY: the observer is alive.
        let source = unsafe { AXObserverGetRunLoopSource(&object) }?;
        // SAFETY: the source belongs to the live observer; this keeps a count of our own.
        let source = unsafe { CFRetained::retain(source) };
        CFRunLoop::main()?.add_source(Some(&source), modes());
        let held = Some(Held {
            source,
            _object: object,
        });
        Some(Self { pid, held })
    }
}

impl Drop for Observer {
    /// The end comes on the main thread, as that one may still be inside a notice of this very observer.
    fn drop(&mut self) {
        if let Some(held) = self.held.take() {
            mainloop::later(move |_| held.end());
        }
    }
}

/// The main loop's modes, menus and window drags included.
fn modes() -> Option<&'static objc2_core_foundation::CFRunLoopMode> {
    // SAFETY: the system sets the constant before any code runs and never changes it.
    unsafe { kCFRunLoopCommonModes }
}
