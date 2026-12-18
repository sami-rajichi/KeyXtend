//! The app in front and its window (P15), by process and window number alone: no title is ever read, so no Screen
//! Recording permission is asked. The last app that is not ours is kept, so the focus can go back to it.

use crate::ax;
use crate::windows::{self, ours};
use block2::RcBlock;
use kx_module_api::ports::AppRef;
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceDidActivateApplicationNotification,
};
use objc2_foundation::{NSNotification, NSString};
use std::ptr::NonNull;
use std::sync::Once;
use std::sync::atomic::{AtomicI32, Ordering};

/// The process of the last app in front that is not ours; 0 before one was seen.
static LAST: AtomicI32 = AtomicI32::new(0);

/// The layer ordinary app windows lie in; panels, menus and the Dock lie above.
const APP_LAYER: i64 = 0;

/// Runs `work` and lets go at once of what the workspace lent it, as a thread of our own would keep that until its end.
fn lent<R>(work: impl FnOnce() -> R) -> R {
    autoreleasepool(|_| work())
}

/// The app in front, unless it is ours.
fn app() -> Option<Retained<NSRunningApplication>> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    (!ours(app.processIdentifier())).then_some(app)
}

/// The bundle name of the app in front, such as `TextEdit.app`, else its program's name.
pub(crate) fn app_name() -> Option<String> {
    lent(|| {
        let app = app()?;
        let place = app.bundleURL().or_else(|| app.executableURL())?;
        Some(place.lastPathComponent()?.to_string())
    })
}

/// The process of the app in front, unless it is ours.
pub(crate) fn pid() -> Option<i32> {
    lent(|| app().map(|app| app.processIdentifier()))
}

/// The bundle id of the app that runs as process `pid`, such as `com.apple.TextEdit`.
pub(crate) fn bundle(pid: i32) -> Option<String> {
    lent(|| {
        let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
        Some(app.bundleIdentifier()?.to_string())
    })
}

/// The app in front as a copy's app, unless it is ours.
pub(crate) fn app_ref() -> Option<AppRef> {
    lent(|| app().as_deref().and_then(named))
}

/// The running app whose bundle id is `id`.
pub(crate) fn running(id: &str) -> Option<AppRef> {
    lent(|| {
        let id = NSString::from_str(id);
        let apps = NSRunningApplication::runningApplicationsWithBundleIdentifier(&id);
        apps.firstObject().as_deref().and_then(named)
    })
}

/// The bundle id and the shown name of `app`.
fn named(app: &NSRunningApplication) -> Option<AppRef> {
    Some(AppRef {
        id: app.bundleIdentifier()?.to_string(),
        name: app.localizedName()?.to_string(),
    })
}

/// The number of the app window in front that is not ours.
pub(crate) fn window() -> Option<u64> {
    let all = windows::shown();
    let front = all.iter().find(|w| !w.ours() && w.layer == APP_LAYER)?;
    Some(front.id.into())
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
    if let Some(pid) = pid() {
        LAST.store(pid, Ordering::Relaxed);
    }
}

/// The process of the last app in front that is not ours.
pub(crate) fn last() -> Option<i32> {
    note();
    Some(LAST.load(Ordering::Relaxed)).filter(|&pid| pid != 0)
}
