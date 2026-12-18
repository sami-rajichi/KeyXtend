//! The last place the pointer was at over another app, and our windows that page, as the window guard asks for them.
//! macOS tells an app each move it sends another app while it asks, which it does only while the scroll pad is on;
//! a move the front app gets over our own windows is skipped, and nothing but the place is kept.

use super::appkit;
use crate::screens::whole;
use block2::RcBlock;
use kx_module_api::ports::{Point, Rect};
use kx_platform_unix::scroll::{Entries, Entry};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSApplication, NSEvent, NSEventMask, NSScreen, NSWindow};
use objc2_core_foundation::CGPoint;
use objc2_core_graphics::CGEvent;
use objc2_foundation::NSPoint;
use std::cell::RefCell;
use std::ptr::NonNull;
use std::sync::LazyLock;

/// What the guard notes and the scroll target reads.
pub(super) static ENTRIES: LazyLock<Entries> = LazyLock::new(Entries::default);

/// A place's keyboard box until the target reads the real one.
const UNREAD: Rect = Rect {
    x: 0,
    y: 0,
    w: 0,
    h: 0,
};

thread_local! {
    /// What hears the pointer, on the main thread alone.
    static HEARS: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
}

/// Keeps the pointer's last place over other apps from now on, for our window `id`; a call for the main thread.
pub(crate) fn watch(id: u32) {
    ENTRIES.watch(id);
    HEARS.with_borrow_mut(|hears| {
        if hears.is_none() {
            *hears = hear();
        }
    });
}

/// Stops the watch and forgets the place; a call for the main thread.
pub(crate) fn unwatch() {
    ENTRIES.unwatch();
    let Some(hears) = HEARS.take() else { return };
    #[allow(unsafe_code, reason = "The call takes what `hear` gave back.")]
    // SAFETY: the object is the one the system gave for our own watch, removed once.
    unsafe {
        NSEvent::removeMonitor(&hears);
    }
}

/// Marks our window `id` as one that pages.
pub(crate) fn mark(id: u32) {
    ENTRIES.mark(id);
}

/// Hears each move of the pointer over another app, and each click there, as some pointers jump.
fn hear() -> Option<Retained<AnyObject>> {
    let moves =
        NSEventMask::MouseMoved | NSEventMask::LeftMouseDown | NSEventMask::LeftMouseDragged;
    let heard = RcBlock::new(|event: NonNull<NSEvent>| {
        #[allow(unsafe_code, reason = "The event is read only while it is told.")]
        // SAFETY: the system passes a live event for the length of this call.
        let event = unsafe { event.as_ref() };
        let Some(event) = event.CGEvent() else { return };
        let at = CGEvent::location(Some(&event));
        if over_ours(at) {
            return;
        }
        let at = Point {
            x: whole(at.x),
            y: whole(at.y),
        };
        ENTRIES.seen(Entry {
            at,
            keyboard: UNREAD,
        });
    });
    NSEvent::addGlobalMonitorForEventsMatchingMask_handler(moves, &heard)
}

/// True when a click at the event's place `at` would land on a window of ours, as macOS sends a move over our panels
/// to the app in front; the place is the event's own, as the pointer may have gone on before the event is told.
fn over_ours(at: CGPoint) -> bool {
    let Some(main) = MainThreadMarker::new() else {
        return false;
    };
    let screens = NSScreen::screens(main).to_vec();
    let height = screens.first().map_or(0.0, |s| s.frame().size.height);
    let (x, y) = appkit((at.x, at.y), height);
    let hit =
        NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(NSPoint::new(x, y), 0, main);
    NSApplication::sharedApplication(main)
        .windowWithWindowNumber(hit)
        .is_some()
}
