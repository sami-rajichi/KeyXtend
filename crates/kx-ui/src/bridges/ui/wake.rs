//! `Ui`'s wakes on the Qt thread: the object takes the hub's wakes as it starts and each tells QML what changed. A wake
//! that changed what the windows draw, the look or a language, runs the redraw steps once: the new look's fonts load
//! before QML reads it, each shown window drops what Qt cached for the last one, and the last fonts go (ADR-0023).

use super::qobject;
use crate::bridges::device::release_after_frame;
use crate::bridges::snips::made;
use crate::hub::{Hub, Wake};
use cxx_qt::{CxxQtType, Threading};
use kx_platform::ui::TrayEvent;
use std::pin::Pin;
#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicUsize, Ordering};

/// The counts `wakes` reads; debug builds only.
#[cfg(debug_assertions)]
static HANDLED: AtomicUsize = AtomicUsize::new(0);
#[cfg(debug_assertions)]
static RELOOKS: AtomicUsize = AtomicUsize::new(0);

/// How many wakes the Qt thread handled, and how many of them ran the redraw steps, with the windows' release and the
/// font drop; for tests.
#[cfg(debug_assertions)]
#[must_use]
pub fn wakes() -> (usize, usize) {
    (
        HANDLED.load(Ordering::Relaxed),
        RELOOKS.load(Ordering::Relaxed),
    )
}

impl cxx_qt::Initialize for qobject::Ui {
    fn initialize(mut self: Pin<&mut Self>) {
        let Some(hub) = self.rust().hub.clone() else {
            return;
        };
        let qt = self.qt_thread();
        hub.set_waker(Box::new(move |wake| {
            // A queue refused after the object is gone has nobody left to tell.
            let _ = qt.queue(move |ui| woken(ui, wake));
        }));
        // Once Qt's loop runs, a later copy that waits since the start is answered.
        let _ = self.qt_thread().queue(|ui| ui.with((), Hub::caught_up));
        match hub.watch() {
            Ok(watch) => self.as_mut().rust_mut().watch = Some(watch),
            Err(e) => tracing::warn!(error = %e, "the system look will not be followed"),
        }
    }
}

/// Tells QML what changed, so no text asks Qt for a family it lacks: `fonts_changed` comes after the wake's signal.
/// When what the windows draw is new, each shown window then drops what Qt cached for the last one once it drew it.
fn woken(mut ui: Pin<&mut qobject::Ui>, wake: Wake) {
    let redraw = ui.as_mut().redrawn(wake);
    match wake {
        Wake::Settings => ui.as_mut().settings_changed(),
        Wake::Texts => ui.as_mut().texts_changed(),
        // QML drew the keys at the relabel that switched them, so only the redraw steps run.
        Wake::Layout => {}
        Wake::Look => ui.as_mut().look_changed(),
        Wake::Notices => ui.as_mut().notices_waiting(),
        Wake::Show => ui.as_mut().show_asked(),
        Wake::Asked => ui.with((), Hub::caught_up),
        Wake::End => ui.as_mut().quit_asked(),
        Wake::Tray(TrayEvent::Click(at)) => ui.as_mut().tray_clicked(at.x, at.y),
        Wake::Tray(TrayEvent::Away) => ui.as_mut().tray_away(),
        Wake::Assist => ui.as_mut().assist_changed(),
        Wake::Keys => ui.as_mut().keys_changed(),
        Wake::Scroll => ui.as_mut().scroll_changed(),
        Wake::Words => ui.as_mut().words_changed(),
        Wake::Clip => ui.as_mut().clip_changed(),
        Wake::Sel => ui.as_mut().sel_changed(),
        Wake::Page { back } => ui.with((), |h| h.turn_page(back)),
        Wake::Aside => {
            let shielded = ui.with(false, |h| h.shield_aside(&made));
            ui.as_mut().aside_asked();
            ui.with((), |h| h.aside_shown(shielded));
        }
    }
    if redraw && ui.with(false, Hub::drop_fonts) {
        ui.as_mut().fonts_changed();
    }
    if redraw {
        release_after_frame();
    }
    #[cfg(debug_assertions)]
    {
        HANDLED.fetch_add(1, Ordering::Relaxed);
        RELOOKS.fetch_add(usize::from(redraw), Ordering::Relaxed);
    }
}

impl qobject::Ui {
    /// True when `wake` changed what the windows draw from what they drew before, which it keeps instead (the hub's
    /// `redrawn`); noted before QML reads it, so a change landing meanwhile still differs at its own wake. Reading it
    /// loads the new look's fonts.
    fn redrawn(mut self: Pin<&mut Self>, wake: Wake) -> bool {
        let Some(hub) = self.rust().hub.clone() else {
            return false;
        };
        hub.redrawn(wake, &mut self.as_mut().rust_mut().drawn)
    }
}
