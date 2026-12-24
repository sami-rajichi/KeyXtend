//! The menu-bar icon on macOS (P15): a status item whose click opens our own menu, and the watch for a click or a switch
//! elsewhere, which closes it. The item lives on the main thread; the handle only asks for changes there.

use crate::mainloop;
use crate::screens::MacScreens;
use block2::RcBlock;
use kx_platform::ui::{OnTray, Screens, Tray, TrayEvent, TrayIcon, TrayImage, UiError};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSBitmapFormat, NSBitmapImageRep, NSDeviceRGBColorSpace, NSEvent, NSEventMask, NSImage,
    NSStatusBar, NSStatusItem, NSVariableStatusItemLength, NSWindow, NSWorkspace,
    NSWorkspaceDidActivateApplicationNotification,
};
use objc2_foundation::{NSNotification, NSObject, NSSize, NSString};
use serde::Deserialize;
use std::cell::RefCell;
use std::ptr::{self, NonNull};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

/// The table, compiled in so it is never read from disk.
static TABLE: LazyLock<Option<Table>> =
    LazyLock::new(|| toml::from_str(include_str!("tray.toml")).ok());

/// The code of a refusal, as `AppKit` gives none.
const REFUSED: i32 = 0;
/// Bits per colour, colours per pixel and bytes per pixel of the port's RGBA pictures.
const BITS: isize = 8;
const COLOURS: isize = 4;
const PIXEL: usize = 4;

/// The table as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    side_pt: u32,
    scale: u32,
}

/// The listener, called on the main thread.
type Heard = Arc<Mutex<OnTray>>;

/// Tells the listener `event`; a panic elsewhere leaves nothing half changed here.
fn tell(heard: &Heard, event: TrayEvent) {
    heard.lock().unwrap_or_else(PoisonError::into_inner)(event);
}

thread_local! {
    /// The icon that shows, on the main thread alone.
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// The status item, what hears its clicks, and the two watches for anything elsewhere.
struct Shown {
    item: Retained<NSStatusItem>,
    _target: Retained<Target>,
    clicks: Option<Retained<AnyObject>>,
    switches: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl Drop for Shown {
    #[allow(
        unsafe_code,
        reason = "Each watch is let go by the object that made it."
    )]
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
        if let Some(clicks) = &self.clicks {
            // SAFETY: the monitor came from `addGlobalMonitorForEvents…` and is removed once, here.
            unsafe { NSEvent::removeMonitor(clicks) };
        }
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let watch: &AnyObject = self.switches.as_ref();
        // SAFETY: the observer came from this center and is removed once, here.
        unsafe { center.removeObserver(watch) };
    }
}

define_class!(
    // SAFETY: `NSObject` asks nothing of its subclasses, and this one has no `Drop` of its own.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Heard]
    #[name = "KXTrayTarget"]
    /// Hears the icon's clicks.
    struct Target;

    impl Target {
        /// The icon was clicked.
        #[unsafe(method(clicked:))]
        fn clicked(&self, _: Option<&AnyObject>) {
            if let Ok(at) = MacScreens.cursor() {
                tell(self.ivars(), TrayEvent::Click(at));
            }
        }
    }
);

impl Target {
    /// A target that tells `heard`.
    fn new(main: MainThreadMarker, heard: Heard) -> Retained<Self> {
        let this = Self::alloc(main).set_ivars(heard);
        #[allow(unsafe_code, reason = "The superclass's own initialiser.")]
        // SAFETY: `NSObject`'s `init` takes nothing and gives the object itself.
        unsafe {
            msg_send![super(this), init]
        }
    }
}

/// The menu-bar icon.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacTray;

/// The icon while it shows.
struct Icon;

impl Tray for MacTray {
    fn icon_px(&self) -> u32 {
        TABLE.as_ref().map_or(1, |t| t.side_pt * t.scale)
    }

    fn show(&self, image: &TrayImage, tip: &str, on: OnTray) -> Result<Box<dyn TrayIcon>, UiError> {
        let (image, tip) = (image.clone(), tip.to_owned());
        let heard: Heard = Arc::new(Mutex::new(on));
        let shown = mainloop::ask(move |main| {
            let shown = show(main, &image, &tip, &heard);
            let done = shown.is_some();
            SHOWN.with_borrow_mut(|s| *s = shown);
            done
        });
        if shown == Some(true) {
            return Ok(Box::new(Icon));
        }
        Err(UiError::Refused(REFUSED))
    }
}

impl TrayIcon for Icon {
    fn set(&self, image: &TrayImage, tip: &str) -> Result<(), UiError> {
        let (image, tip) = (image.clone(), tip.to_owned());
        let set = mainloop::ask(move |main| {
            SHOWN.with_borrow(|s| s.as_ref().and_then(|s| draw(main, &s.item, &image, &tip)))
        });
        set.flatten().ok_or(UiError::Refused(REFUSED))
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        mainloop::later(|_| drop(SHOWN.take()));
    }
}

/// The window macOS puts the icon in, which is listed among our own.
pub(crate) fn window(main: MainThreadMarker) -> Option<Retained<NSWindow>> {
    SHOWN.with_borrow(|s| s.as_ref()?.item.button(main)?.window())
}

/// Puts the icon in the menu bar and watches for anything elsewhere.
fn show(main: MainThreadMarker, image: &TrayImage, tip: &str, heard: &Heard) -> Option<Shown> {
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    draw(main, &item, image, tip)?;
    let button = item.button(main)?;
    let target = Target::new(main, Arc::clone(heard));
    #[allow(unsafe_code, reason = "The target and its method are our own class's.")]
    // SAFETY: the target answers `clicked:` and is kept as long as the item, which holds it weakly.
    unsafe {
        button.setTarget(Some(&target));
        button.setAction(Some(sel!(clicked:)));
    }
    button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
    let (clicks, switches) = away(heard);
    Some(Shown {
        item,
        _target: target,
        clicks,
        switches,
    })
}

/// Tells `heard` of each click in another app and each switch to one.
fn away(
    heard: &Heard,
) -> (
    Option<Retained<AnyObject>>,
    Retained<ProtocolObject<dyn NSObjectProtocol>>,
) {
    let on = Arc::clone(heard);
    let click = RcBlock::new(move |_: NonNull<NSEvent>| tell(&on, TrayEvent::Away));
    let mask = NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown;
    let clicks = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &click);
    let on = Arc::clone(heard);
    let switch = RcBlock::new(move |_: NonNull<NSNotification>| tell(&on, TrayEvent::Away));
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    #[allow(unsafe_code, reason = "The notice's name is a constant of the system.")]
    // SAFETY: the name is AppKit's own, no object filters it, and the center copies and keeps the block.
    let switches = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidActivateApplicationNotification),
            None,
            None,
            &switch,
        )
    };
    (clicks, switches)
}

/// Draws `image` on `item` with the tip `tip`; `None` when a part could not be made.
fn draw(main: MainThreadMarker, item: &NSStatusItem, image: &TrayImage, tip: &str) -> Option<()> {
    let button = item.button(main)?;
    let side = f64::from(TABLE.as_ref()?.side_pt);
    button.setImage(Some(&*picture(image, side)?));
    button.setToolTip(Some(&NSString::from_str(tip)));
    Some(())
}

/// `image` as an `AppKit` picture, `side` points square whatever its pixels.
pub(crate) fn picture(image: &TrayImage, side: f64) -> Option<Retained<NSImage>> {
    let (w, h) = (
        isize::try_from(image.width()).ok()?,
        isize::try_from(image.height()).ok()?,
    );
    #[allow(
        unsafe_code,
        reason = "The bitmap is made empty, then filled within its own size."
    )]
    // SAFETY: null planes ask the bitmap to own its pixels, the sizes and colour space match, and every byte copied
    // stays inside the `w * h * PIXEL` bytes it made, as `rgba` holds exactly that many (`TrayImage::new`).
    let bitmap = unsafe {
        let bitmap = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bitmapFormat_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            ptr::null_mut(),
            w,
            h,
            BITS,
            COLOURS,
            true,
            false,
            NSDeviceRGBColorSpace,
            NSBitmapFormat::AlphaNonpremultiplied,
            w.checked_mul(isize::try_from(PIXEL).ok()?)?,
            BITS * COLOURS,
        )?;
        let pixels = NonNull::new(bitmap.bitmapData())?;
        ptr::copy_nonoverlapping(image.rgba().as_ptr(), pixels.as_ptr(), image.rgba().len());
        bitmap
    };
    let picture = NSImage::initWithSize(NSImage::alloc(), NSSize::new(side, side));
    picture.addRepresentation(&bitmap);
    Some(picture)
}
