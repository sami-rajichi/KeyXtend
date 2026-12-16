//! The system look on macOS (P15): dark mode, the accent and reduced motion, from the user's own settings, heard again at
//! each change.

use crate::mainloop;
use block2::RcBlock;
use kx_platform::ui::{Accent, Rgba, SysLook, SystemLook, UiError, WatchGuard};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2_app_kit::{NSColor, NSColorSpace, NSWorkspace};
use objc2_foundation::{
    NSDistributedNotificationCenter, NSLocale, NSNotification, NSString, NSUserDefaults,
};
use std::cell::RefCell;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex, PoisonError};

/// The user's setting that holds the mode, and what it says in dark mode; it is absent in light mode.
const MODE: &str = "AppleInterfaceStyle";
const DARK: &str = "Dark";
/// The notices macOS sends every app as the mode and the colours change. Both carry long-standing names that no header
/// declares; Chromium and Qt listen to them too.
const CHANGES: [&str; 2] = [
    "AppleInterfaceThemeChangedNotification",
    "AppleColorPreferencesChangedNotification",
];

/// What hears a change.
type Heard = Arc<Mutex<Box<dyn Fn(SysLook) + Send>>>;
/// One watch on a notice.
type Watch = Retained<ProtocolObject<dyn NSObjectProtocol>>;

thread_local! {
    /// The watches that run, on the main thread alone, where their notices come.
    static WATCHES: RefCell<Vec<Watch>> = const { RefCell::new(Vec::new()) };
}

/// The look of this Mac.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacLook;

impl SystemLook for MacLook {
    fn read(&self) -> SysLook {
        mainloop::ask(|_| read()).unwrap_or_default()
    }

    fn watch(&self, on_change: Box<dyn Fn(SysLook) + Send>) -> Result<WatchGuard, UiError> {
        let heard: Heard = Arc::new(Mutex::new(on_change));
        mainloop::later(move |_| {
            let center = NSDistributedNotificationCenter::defaultCenter();
            let made = CHANGES.map(|name| watch(&center, name, &heard));
            WATCHES.with_borrow_mut(|w| w.extend(made));
        });
        Ok(WatchGuard::new(|| mainloop::later(|_| stop())))
    }

    fn ui_language(&self) -> String {
        let first = NSLocale::preferredLanguages().to_vec().into_iter().next();
        first.map(|l| l.to_string()).unwrap_or_default()
    }
}

/// The look now; the pointer keeps the port's own default, as macOS gives its size to no app.
fn read() -> SysLook {
    let mode = NSUserDefaults::standardUserDefaults().stringForKey(&NSString::from_str(MODE));
    let accent = rgba(&NSColor::controlAccentColor());
    SysLook {
        dark: mode.is_some_and(|m| m.to_string() == DARK),
        accent: accent.map(|c| Accent {
            on_light: c,
            on_dark: c,
        }),
        anim_off: NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion(),
        ..SysLook::default()
    }
}

/// `colour` as opaque sRGB bytes.
fn rgba(colour: &NSColor) -> Option<Rgba> {
    let c = colour.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
    let byte = |part: f64| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Clamped to a byte's range first."
        )]
        let byte = (part * f64::from(u8::MAX))
            .round()
            .clamp(0.0, f64::from(u8::MAX)) as u8;
        byte
    };
    let [r, g, b] = [c.redComponent(), c.greenComponent(), c.blueComponent()].map(byte);
    Some([r, g, b, u8::MAX])
}

/// Tells `heard` the look at each notice `name`.
fn watch(center: &NSDistributedNotificationCenter, name: &str, heard: &Heard) -> Watch {
    let on = Arc::clone(heard);
    let block = RcBlock::new(move |_: NonNull<NSNotification>| {
        on.lock().unwrap_or_else(PoisonError::into_inner)(read());
    });
    #[allow(
        unsafe_code,
        reason = "The center's own call takes any name and object."
    )]
    // SAFETY: no object filters the notice, and the center copies and keeps the block.
    unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(&NSString::from_str(name)),
            None,
            None,
            &block,
        )
    }
}

/// Ends every watch.
fn stop() {
    let center = NSDistributedNotificationCenter::defaultCenter();
    for w in WATCHES.take() {
        let watch: &AnyObject = w.as_ref();
        #[allow(
            unsafe_code,
            reason = "Each watch is let go by the center that made it."
        )]
        // SAFETY: the observer came from this center and is removed once, here.
        unsafe {
            center.removeObserver(watch);
        }
    }
}
