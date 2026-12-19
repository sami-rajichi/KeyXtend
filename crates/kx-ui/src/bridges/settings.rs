//! The `Settings` object: the Settings window's view as JSON, the theme cards' pictures, its title and header names,
//! its clicks, opening and closing with the focus given back, where it opens, how big, and where it was moved, the
//! slots a page holds, the writes that wait, and its taskbar icon (`cpp/winicon.h`). It takes the hub's Settings wakes
//! as it starts and tells QML on the Qt thread, so make one, at the app's root.

use super::{hub, keyboard_box, qs};
use crate::hub::{Hub, NO_WAIT, NULL, SettingsWake, json};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QImage, QString};
use kx_module_api::ports::Point;
use std::pin::Pin;
use std::sync::Arc;

/// The cxx-qt bridge that makes `Settings` a QML type.
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: the headers and types are cxx-qt-lib's own QString and QImage bindings, so both sides match.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        include!("cxx-qt-lib/qimage.h");
        /// Qt string.
        type QString = cxx_qt_lib::QString;
        /// Qt's picture in memory.
        type QImage = cxx_qt_lib::QImage;
    }

    // SAFETY: `winicon.h` declares `window_icon` with exactly this signature; it reads Qt's window list, so only the
    // GUI thread calls it, as only this object's `set_icon` does.
    unsafe extern "C++" {
        include!("kx-ui/cpp/winicon.h");

        /// Gives our windows titled `title` `picture` as their icon; false for an empty picture or no such window.
        #[namespace = "kxui"]
        fn window_icon(title: &QString, picture: &QImage) -> bool;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Settings = super::SettingsRust;

        /// The window's view as JSON, every word in the keyboard's language, or null before the desk.
        #[qinvokable]
        fn view(&self) -> QString;

        /// Each shipped theme's light and dark picture as JSON `{id: {light, dark}}`, which the theme cards draw.
        #[qinvokable]
        fn looks(&self) -> QString;

        /// The window's title in the keyboard's language, which the guard spares it by.
        #[qinvokable]
        fn title(&self) -> QString;

        /// The header's buttons' names as JSON `{minimise, close, grip}`, which hold before the view.
        #[qinvokable]
        fn head(&self) -> QString;

        /// A click of `kind` on row `key` of `owner` with `arg`; true when it changed something.
        #[qinvokable]
        fn act(&self, kind: &QString, owner: &QString, key: &QString, arg: i32) -> bool;

        /// The tray's Settings row: the window opens, or comes forward.
        #[qinvokable]
        fn ask(&self);

        /// The window is about to show.
        #[qinvokable]
        fn open(&self);

        /// The window is about to hide: the waiting writes go and the focus goes back, while it still has it.
        #[qinvokable]
        fn close(&self);

        /// The window is about to minimise: the focus goes back, while it still has it.
        #[qinvokable]
        fn minimised(&self);

        /// Where a `w` by `h` window opens beside keyboard box `over` (JSON, null while it hides) and its size there,
        /// JSON `{x, y}` in physical pixels and `{w, h}` in Qt units, or null with no screen.
        #[qinvokable]
        fn place(&self, over: &QString, w: f64, h: f64) -> QString;

        /// The page has `room` Qt units for its rows and a note's band is `band` high; gives the slots a page holds now.
        #[qinvokable]
        fn fit(&self, room: f64, band: f64) -> i32;

        /// The user moved the window to physical (`x`, `y`).
        #[qinvokable]
        fn moved(&self, x: i32, y: i32);

        /// How long until the next write is due, in ms, or -1 while none waits.
        #[qinvokable]
        fn wait_ms(&self) -> i64;

        /// Writes the changes that have been quiet long enough.
        #[qinvokable]
        fn apply(&self);

        /// Sets `picture` as the icon of the window titled `title`; false when it could not.
        #[qinvokable]
        fn set_icon(&self, title: &QString, picture: &QImage) -> bool;

        /// A new view: read `view` and `title`.
        #[qsignal]
        fn view_changed(self: Pin<&mut Self>);

        /// The gear key or the tray asks the window to open, or to come forward.
        #[qsignal]
        fn open_asked(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Settings {}
    impl cxx_qt::Initialize for Settings {}
}

/// Rust side of `Settings`.
pub struct SettingsRust {
    hub: Option<Arc<Hub>>,
}

impl Default for SettingsRust {
    fn default() -> Self {
        Self { hub: hub() }
    }
}

impl cxx_qt::Initialize for qobject::Settings {
    fn initialize(self: Pin<&mut Self>) {
        let Some(hub) = self.rust().hub.clone() else {
            return;
        };
        let qt = self.qt_thread();
        hub.set_settings_waker(Box::new(move |what| {
            // A queue refused after the object is gone has nobody left to tell.
            let _ = match what {
                SettingsWake::View => qt.queue(qobject::Settings::view_changed),
                SettingsWake::Open => qt.queue(qobject::Settings::open_asked),
            };
        }));
    }
}

impl qobject::Settings {
    fn view(&self) -> QString {
        qs(&self.with(NULL.to_owned(), Hub::settings_view))
    }

    fn looks(&self) -> QString {
        qs(&self.with(NULL.to_owned(), Hub::settings_looks))
    }

    fn title(&self) -> QString {
        qs(&self.with(String::new(), Hub::settings_title_shown))
    }

    fn head(&self) -> QString {
        qs(&self.with(NULL.to_owned(), Hub::settings_head))
    }

    fn act(&self, kind: &QString, owner: &QString, key: &QString, arg: i32) -> bool {
        let (kind, owner, key) = (kind.to_string(), owner.to_string(), key.to_string());
        let hub = self.rust().hub.as_ref();
        hub.is_some_and(|h| h.settings_act(&kind, &owner, &key, arg))
    }

    fn ask(&self) {
        self.with((), Hub::settings_ask);
    }

    fn open(&self) {
        if let Some(hub) = self.rust().hub.as_ref() {
            hub.settings_open();
        }
    }

    fn close(&self) {
        self.with((), Hub::settings_close);
    }

    fn minimised(&self) {
        self.with((), Hub::settings_minimised);
    }

    fn place(&self, over: &QString, w: f64, h: f64) -> QString {
        let Ok(over) = keyboard_box(&over.to_string()) else {
            tracing::warn!("QML sent a keyboard box that does not read");
            return qs(NULL);
        };
        qs(&json(
            &self.with(None, |hub| hub.settings_place(over, w, h)),
        ))
    }

    fn fit(&self, room: f64, band: f64) -> i32 {
        let per = self.with(1, |h| h.settings_fit(room, band));
        i32::try_from(per).unwrap_or(i32::MAX)
    }

    fn moved(&self, x: i32, y: i32) {
        self.with((), |h| h.settings_moved(Point { x, y }));
    }

    fn wait_ms(&self) -> i64 {
        self.with(NO_WAIT, Hub::settings_wait_ms)
    }

    fn apply(&self) {
        self.with((), Hub::settings_apply);
    }

    #[allow(clippy::unused_self, reason = "cxx-qt invokables take the object")]
    fn set_icon(&self, title: &QString, picture: &QImage) -> bool {
        let set = qobject::window_icon(title, picture);
        if !set {
            tracing::warn!("the Settings window's icon could not be set");
        }
        set
    }

    /// `f` over the hub, or `none` before the app installed one.
    fn with<T>(&self, none: T, f: impl FnOnce(&Hub) -> T) -> T {
        self.rust().hub.as_deref().map_or(none, f)
    }
}
