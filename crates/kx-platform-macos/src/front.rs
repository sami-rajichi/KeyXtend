//! The app in front and its window (P15), by process and window number alone: no title is ever read, so no Screen
//! Recording permission is asked. The last app that is not ours is kept, so the focus can go back to it.

use crate::ax;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceDidActivateApplicationNotification,
};
use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_graphics::{
    CGWindowListCopyWindowInfo, CGWindowListOption, kCGNullWindowID, kCGWindowLayer,
    kCGWindowNumber, kCGWindowOwnerPID,
};
use objc2_foundation::NSNotification;
use std::process;
use std::ptr::NonNull;
use std::sync::Once;
use std::sync::atomic::{AtomicI32, Ordering};

/// One window as Core Graphics describes it.
type Window = CFDictionary<CFString, CFType>;

/// The process of the last app in front that is not ours; 0 before one was seen.
static LAST: AtomicI32 = AtomicI32::new(0);

/// The layer ordinary app windows lie in; panels, menus and the Dock lie above.
const APP_LAYER: i64 = 0;

/// The app in front, unless it is ours.
fn app() -> Option<Retained<NSRunningApplication>> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    (!ours(app.processIdentifier())).then_some(app)
}

/// True for this process.
fn ours(pid: i32) -> bool {
    u32::try_from(pid) == Ok(process::id())
}

/// The bundle name of the app in front, such as `TextEdit.app`, else its program's name.
pub(crate) fn app_name() -> Option<String> {
    let app = app()?;
    let place = app.bundleURL().or_else(|| app.executableURL())?;
    Some(place.lastPathComponent()?.to_string())
}

/// The process of the app in front, unless it is ours.
pub(crate) fn pid() -> Option<i32> {
    app().map(|app| app.processIdentifier())
}

/// The bundle id of the app that runs as process `pid`, such as `com.apple.TextEdit`.
pub(crate) fn bundle(pid: i32) -> Option<String> {
    let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
    Some(app.bundleIdentifier()?.to_string())
}

/// The number of the app window in front that is not ours.
pub(crate) fn window() -> Option<u64> {
    let seen = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let list = CGWindowListCopyWindowInfo(seen, kCGNullWindowID)?;
    #[allow(
        unsafe_code,
        reason = "The list's element type, which its header names."
    )]
    // SAFETY: `CGWindow.h` says the array holds one dictionary per window, each with string keys.
    let list = unsafe { CFRetained::cast_unchecked::<CFArray<Window>>(list) };
    list.iter().find_map(|w| number_of_app(&w))
}

/// The number of `w` when it is another app's ordinary window.
fn number_of_app(w: &Window) -> Option<u64> {
    #[allow(unsafe_code, reason = "The keys are Core Graphics' own constants.")]
    // SAFETY: the constants are set before any code runs and never change.
    let (layer, owner, number) = unsafe { (kCGWindowLayer, kCGWindowOwnerPID, kCGWindowNumber) };
    let read = |key: &CFString| w.get(key)?.downcast::<CFNumber>().ok()?.as_i64();
    let pid = i32::try_from(read(owner)?).ok()?;
    let app = !ours(pid) && read(layer) == Some(APP_LAYER);
    u64::try_from(read(number)?).ok().filter(|_| app)
}

/// Keeps the last app in front from now on, one watch for the whole run.
pub(crate) fn watch() {
    static WATCHED: Once = Once::new();
    WATCHED.call_once(|| {
        note();
        let heard = RcBlock::new(|_: NonNull<NSNotification>| {
            note();
            ax::wake();
        });
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        #[allow(unsafe_code, reason = "The notice's name is a constant of the system.")]
        // SAFETY: the name is AppKit's own, no object filters it, and the center copies and keeps the block.
        let _ = unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceDidActivateApplicationNotification),
                None,
                None,
                &heard,
            )
        };
    });
}

/// Keeps the app in front when it is not ours.
fn note() {
    if let Some(app) = app() {
        LAST.store(app.processIdentifier(), Ordering::Relaxed);
    }
}

/// The process of the last app in front that is not ours.
pub(crate) fn last() -> Option<i32> {
    note();
    Some(LAST.load(Ordering::Relaxed)).filter(|&pid| pid != 0)
}
