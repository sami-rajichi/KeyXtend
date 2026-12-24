//! Settings in the Dock on macOS (P14). The app is an agent with no Dock icon (`LSUIElement`); while Settings is open
//! it shows one with Settings' drawing, as the Dock takes neither from a window. Its label stays the app's own name. It
//! asks for no focus: only opening Settings does.

use crate::mainloop;
use crate::tray::picture;
use kx_platform::ui::{TaskButton, TrayImage, UiError};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

/// The code of a refusal, as `AppKit` gives none.
const REFUSED: i32 = 0;

/// The Dock icon while Settings is open; only its picture is Settings' own, so `dress` leaves the title unused.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacTaskButton;

impl TaskButton for MacTaskButton {
    fn dress(&self, _: &str, icon: &TrayImage) -> Result<(), UiError> {
        let icon = icon.clone();
        let shown = mainloop::ask(move |main| {
            let app = NSApplication::sharedApplication(main);
            let shown = app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
            let side = f64::from(icon.width());
            let picture = picture(&icon, side)?;
            #[allow(unsafe_code, reason = "The setter asks for a picture, never none.")]
            // SAFETY: on the main thread, with a picture that AppKit keeps for itself.
            unsafe {
                app.setApplicationIconImage(Some(&picture));
            }
            shown.then_some(())
        });
        shown.flatten().ok_or(UiError::Refused(REFUSED))
    }

    fn undress(&self, _: &str) {
        mainloop::later(|main| {
            let app = NSApplication::sharedApplication(main);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
        });
    }
}
