//! The window guard on macOS (P15): our panels lie in the level Apple keeps for assistive tools, over menus, the Dock and
//! full-screen apps on every Space, and a click on one never brings our app forward. Qt makes each no-focus window an
//! `NSPanel`; Settings is a plain window, so it is left alone.

use crate::front;
use crate::scroll::path;
use crate::tray;
use kx_module_api::ports::Rect;
use kx_platform::ui::{FocusToken, UiError, Watched, WindowGuard};
use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{MainThreadMarker, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationOptions, NSPanel, NSRunningApplication, NSWindow,
    NSWindowCollectionBehavior, NSWindowOrderingMode, NSWindowSharingType, NSWindowStyleMask,
};
use objc2_core_graphics::{CGWindowLevelForKey, CGWindowLevelKey};
use std::time::Duration;

/// The code of a refusal, as `AppKit` gives none: a call off the main thread.
const OFF_MAIN: i32 = 0;

/// Keeps our panels in front and unfocused.
#[derive(Clone, Copy, Debug)]
pub struct MacGuard(());

impl MacGuard {
    /// The guard, which hears from now on which app is in front.
    #[must_use]
    pub fn new() -> Self {
        front::watch();
        Self(())
    }
}

impl Default for MacGuard {
    fn default() -> Self {
        Self::new()
    }
}

/// The main thread, which alone may touch a window.
fn main() -> Result<MainThreadMarker, UiError> {
    MainThreadMarker::new().ok_or(UiError::Refused(OFF_MAIN))
}

/// Our windows, shown or not, whose title `wanted` takes; `NoWindow` without one. The menu-bar icon's is macOS' to lay.
fn windows(wanted: impl Fn(&str) -> bool) -> Result<Vec<Retained<NSWindow>>, UiError> {
    let main = main()?;
    let icon = tray::window(main);
    let mut ours = NSApplication::sharedApplication(main).windows().to_vec();
    ours.retain(|w| icon.as_ref() != Some(w) && wanted(&w.title().to_string()));
    if ours.is_empty() {
        return Err(UiError::NoWindow);
    }
    Ok(ours)
}

/// Our shown windows titled `title`.
fn shown(title: &str) -> Result<Vec<Retained<NSWindow>>, UiError> {
    let mut ours = windows(|t| t == title)?;
    ours.retain(|w| w.isVisible());
    if ours.is_empty() {
        return Err(UiError::NoWindow);
    }
    Ok(ours)
}

/// The window server's numbers of our shown windows titled `title`.
fn numbers(title: &str) -> Result<impl Iterator<Item = u32>, UiError> {
    let ours = shown(title)?.into_iter();
    Ok(ours.filter_map(|w| u32::try_from(w.windowNumber()).ok()))
}

/// Guards `window` when it is one of our panels; false for a plain window.
fn guard(window: &NSWindow) -> bool {
    let Some(panel) = window.downcast_ref::<NSPanel>() else {
        return false;
    };
    let quiet = NSWindowStyleMask::NonactivatingPanel;
    if !panel.styleMask().contains(quiet) {
        panel.setStyleMask(panel.styleMask() | quiet);
    }
    keep_inactive(panel);
    panel.setLevel(level());
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    panel.setHidesOnDeactivate(false);
    panel.setCanHide(false);
    panel.setBecomesKeyOnlyIfNeeded(true);
    true
}

/// The level Apple keeps for assistive tools, over menus and full-screen apps.
fn level() -> isize {
    let level = CGWindowLevelForKey(CGWindowLevelKey::AssistiveTechHighWindowLevelKey);
    isize::try_from(level).unwrap_or_default()
}

/// Tells the window server that clicks on `panel` activate nothing. The style alone does it only for a panel made with
/// it, and Qt adds it after; `AppKit`'s own setter, which Chromium calls too, sets the missing mark.
#[allow(
    unsafe_code,
    reason = "A private setter, called only where the system has it."
)]
fn keep_inactive(panel: &NSPanel) {
    if panel.respondsToSelector(sel!(_setPreventsActivation:)) {
        // SAFETY: the panel answers this selector, which takes one `BOOL` and gives nothing.
        let () = unsafe { msg_send![panel, _setPreventsActivation: true] };
    }
}

impl WindowGuard for MacGuard {
    fn guard_own(&self, spare: &[&str], top: Option<&str>) -> Result<usize, UiError> {
        let mut ours = windows(|t| !spare.contains(&t)).or_else(|e| match e {
            UiError::NoWindow => Ok(Vec::new()),
            UiError::Refused(_) => Err(e),
        })?;
        ours.retain(|w| w.isVisible());
        let guarded = ours.iter().filter(|w| guard(w)).count();
        for w in ours
            .iter()
            .filter(|w| Some(w.title().to_string().as_str()) == top)
        {
            w.orderFrontRegardless();
        }
        Ok(guarded)
    }

    /// Nothing to cut: the window server passes a click on a clear pixel of our panels to the window below.
    fn shape(&self, title: &str, _: &[Rect]) -> Result<(), UiError> {
        shown(title).map(drop)
    }

    fn lift_alone(&self, title: &str) -> Result<(), UiError> {
        for w in shown(title)? {
            guard(&w);
            w.orderFrontRegardless();
        }
        Ok(())
    }

    /// The pointer's last place over any other app is kept, as macOS tells each move there while we ask.
    fn watch_entries(&self, title: &str) -> Result<Watched, UiError> {
        numbers(title)?.for_each(path::watch);
        Ok(Watched::Held)
    }

    fn unwatch_entries(&self, _: &str) {
        path::unwatch();
    }

    fn lay_under(&self, title: &str, under: &str) -> Result<(), UiError> {
        let over = shown(under)?.first().map_or(0, |w| w.windowNumber());
        for w in shown(title)? {
            guard(&w);
            w.orderWindow_relativeTo(NSWindowOrderingMode::Below, over);
        }
        Ok(())
    }

    fn lay_low(&self, title: &str) -> Result<(), UiError> {
        for w in windows(|t| t == title)? {
            w.orderWindow_relativeTo(NSWindowOrderingMode::Below, 0);
        }
        Ok(())
    }

    fn mark_pages(&self, title: &str) -> Result<(), UiError> {
        numbers(title)?.for_each(path::mark);
        Ok(())
    }

    /// Since macOS 15 other apps' captures may still see the window; our own leave it out by its sharing type.
    fn shield(&self, title: &str, on: bool) -> Result<(), UiError> {
        let sharing = if on {
            NSWindowSharingType::None
        } else {
            NSWindowSharingType::ReadOnly
        };
        for w in windows(|t| t == title)? {
            w.setSharingType(sharing);
        }
        Ok(())
    }

    fn last_front(&self) -> Option<FocusToken> {
        front::last()
            .and_then(|pid| u64::try_from(pid).ok())
            .map(FocusToken::new)
    }

    fn give_back(&self, keep: Option<&str>) {
        let Ok(main) = main() else { return };
        let app = NSApplication::sharedApplication(main);
        let title = app.keyWindow().map(|w| w.title().to_string());
        if !app.isActive() || (keep.is_some() && title.as_deref() == keep) {
            return;
        }
        let other =
            front::last().and_then(NSRunningApplication::runningApplicationWithProcessIdentifier);
        if let Some(other) = other {
            other.activateWithOptions(NSApplicationActivationOptions::empty());
        }
    }

    /// Nothing lifts our panels back here: their level keeps them in front.
    fn cap_lifts(&self, _: u32, _: Duration) {}
}
