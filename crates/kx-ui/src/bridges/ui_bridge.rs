//! The `Ui` object as Qt sees it: every invokable and signal, declared in one cxx-qt bridge, as cxx-qt asks; the parts
//! in `ui/` hold their bodies. It sits beside `ui.rs`, as a QML module takes its bridges from one folder.

use super::UiRust;

/// The cxx-qt bridge that makes `Ui` a QML type.
#[cxx_qt::bridge]
pub mod qobject {
    // SAFETY: the headers and types are cxx-qt-lib's own QString and QImage bindings, so both sides match.
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Qt string.
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qimage.h");
        /// Qt picture.
        type QImage = cxx_qt_lib::QImage;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Ui = super::UiRust;

        /// The timings and paging, as JSON.
        #[qinvokable]
        fn settings_json(&self) -> QString;

        /// The keyboard's language, its size buttons' texts and the tray's language, as JSON.
        #[qinvokable]
        fn lang_json(&self) -> QString;

        /// The look to draw now, as JSON.
        #[qinvokable]
        fn look_json(&self) -> QString;

        /// The text of translation key `key`, in the keyboard's language.
        #[qinvokable]
        fn text(&self, key: &QString) -> QString;

        /// The text of translation key `key`, in the system's language, for the tray menu.
        #[qinvokable]
        fn tray_text(&self, key: &QString) -> QString;

        /// The name of `id` in group `group`, such as a theme or a top-bar button.
        #[qinvokable]
        fn name_of(&self, group: &QString, id: &QString) -> QString;

        /// The space bar's text from its parts, a JSON list.
        #[qinvokable]
        fn space(&self, parts: &QString) -> QString;

        /// The space bar's pieces from its parts, a JSON list, with the way they read, as JSON.
        #[qinvokable]
        fn space_view(&self, parts: &QString) -> QString;

        /// How many more notices wait behind the one the banner shows; empty for none.
        #[qinvokable]
        fn more_text(&self, n: i32) -> QString;

        /// A pager's number: page `at` of `count`, both from 1.
        #[qinvokable]
        fn page_text(&self, at: i32, count: i32) -> QString;

        /// What readers hear after the Next key's name: the shortcuts layer's page `page` of `pages`, both from 1.
        #[qinvokable]
        fn layer_page_text(&self, page: i32, pages: i32) -> QString;

        /// A shortcut's tip: the text of name key `name_key` and the keys of `steps`, a JSON list of key-name lists.
        #[qinvokable]
        fn keys_tip(&self, name_key: &QString, steps: &QString) -> QString;

        /// A shortcut's keys alone, such as `Ctrl+A, Ctrl+C`, from `steps`, a JSON list of key-name lists.
        #[qinvokable]
        fn keys_text(&self, steps: &QString) -> QString;

        /// The tray picture's side in pixels.
        #[qinvokable]
        fn tray_px(&self) -> i32;

        /// Shows `picture`, scaled to `tray_px`, as the tray icon, or changes it; true when shown.
        #[qinvokable]
        fn tray_show(&self, picture: &QImage) -> bool;

        /// Removes the tray icon; call it before the app ends.
        #[qinvokable]
        fn tray_hide(&self);

        /// Where a `w` by `h` pop-up goes beside the keyboard box `over` (JSON, physical pixels, or null), its left
        /// edge at `left` unless `centred`; a JSON point in physical pixels, or null.
        #[qinvokable]
        fn pop_at(&self, over: &QString, left: f64, centred: bool, w: f64, h: f64) -> QString;

        /// `pop_at` for a pop-up panel, with the share of its size it takes there: JSON `{x, y, fit}`, or null.
        #[qinvokable]
        fn pop_fit(&self, over: &QString, left: f64, centred: bool, w: f64, h: f64) -> QString;

        /// Where a `w` by `h` tray menu goes for a click at (`x`, `y`); a JSON point in physical pixels, or null.
        #[qinvokable]
        fn menu_at(&self, x: i32, y: i32, w: f64, h: f64) -> QString;

        /// The notices waiting for the banner, as JSON `{id, text, retry, ask}`; `ask` is `{yes, no, picks}` or null.
        #[qinvokable]
        fn take_notices(&self) -> QString;

        /// The notices the banner shows, in the keyboard's language now, as `take_notices` gives them.
        #[qinvokable]
        fn shown_notices(&self) -> QString;

        /// Try again on notice `id`; true when its module restarts, and one that asks answers No instead.
        #[qinvokable]
        fn retry(&self, id: i64) -> bool;

        /// OK on notice `id`; one that asks answers No.
        #[qinvokable]
        fn dismiss(&self, id: i64);

        /// Yes or No on asking notice `id`; true when it asked.
        #[qinvokable]
        fn answer(&self, id: i64, yes: bool) -> bool;

        /// Pick `value` on asking notice `id`, which answers Yes with it; true when the notice offered it.
        #[qinvokable]
        fn pick(&self, id: i64, value: &QString) -> bool;

        /// Debug builds only: the churn shows the next theme and saves it; true when it changed.
        #[cfg(debug_assertions)]
        #[qinvokable]
        fn step_theme(&self) -> bool;

        /// Shows the other of light and dark and saves it; true when it changed.
        #[qinvokable]
        fn flip_mode(&self) -> bool;

        /// Puts the chosen backdrop behind window `title`; true when the plate may be see-through.
        #[qinvokable]
        fn backdrop(&self, title: &QString) -> bool;

        /// The icons' URL and type and the compiled-in font files, as JSON `{icons, ext, fonts}`.
        #[qinvokable]
        fn assets(&self) -> QString;

        /// How the user left the keyboard, as JSON `{away, minimised}`, so windows made again leave it the same.
        #[qinvokable]
        fn mode_json(&self) -> QString;

        /// The pointer overlay's state as JSON; reading it lets the next change send `assist_changed`.
        #[qinvokable]
        fn assist_json(&self) -> QString;

        /// The scroll state and the box to outline as JSON; reading it lets the next change send `scroll_changed`.
        #[qinvokable]
        fn scroll_json(&self) -> QString;

        /// Keeps the pointer's last point outside window `title` at each entry, for the scroll pad; false until shown.
        #[qinvokable]
        fn watch_entries(&self, title: &QString) -> bool;

        /// Stops keeping that point for window `title` and forgets it, as the scroll module stops.
        #[qinvokable]
        fn unwatch_entries(&self, title: &QString);

        /// Puts window `title` just under window `under`, as the outline goes under the keyboard; false until shown.
        #[qinvokable]
        fn lay_under(&self, title: &QString, under: &QString) -> bool;

        /// Marks window `title` as one the scroll pad pages, as the open list asks; false until shown and guarded.
        #[qinvokable]
        fn mark_pages(&self, title: &QString) -> bool;

        /// Keeps how the user left the keyboard: away after Close or Minimise, minimised behind the bubble.
        #[qinvokable]
        fn keep_mode(&self, away: bool, minimised: bool);

        /// The keyboard or its bubble drew its first frame, or neither shows, so the start is over (ADR-0118).
        #[qinvokable]
        fn drew(&self);

        /// Asks the app to quit, which stops the modules and then sends `quit_asked`; a gone app ends the UI at once.
        /// False when Quit was asked already, the app is gone, or no hub is installed.
        #[qinvokable]
        fn quit(&self) -> bool;

        /// The chip lane and the menu's switches as JSON, for the top bar.
        #[qinvokable]
        fn words(&self) -> QString;

        /// A click on chip `index` of lane `round`, the round the top bar drew.
        #[qinvokable]
        fn pick_chip(&self, round: i64, index: i32);

        /// A click on the words menu, the email list or a control chip: `kind` names it and `arg` carries its number.
        #[qinvokable]
        fn words_ask(&self, kind: &QString, arg: i32);

        /// A tap the top bar handles alone, such as the words menu button: it sounds as a key does.
        #[qinvokable]
        fn tapped(&self);

        /// The clipboard panel as JSON, every text worded, or null while closed; reading it lets the next change wake.
        #[qinvokable]
        fn clip(&self) -> QString;

        /// A click on the clipboard panel drawn from view `round`: `kind` names it, `arg` its row, filter or page way.
        #[qinvokable]
        fn clip_act(&self, kind: &QString, arg: i32, round: i64);

        /// Shows the clipboard history's folder in the file manager.
        #[qinvokable]
        fn open_folder(&self);

        /// The clipboard panel's windows went a while ago: Qt's cached graphics and the freed memory go (ADR-0023).
        #[qinvokable]
        fn give_back(&self);

        /// The selection strip as JSON, worded, or null while none shows; reading it lets the next change wake.
        #[qinvokable]
        fn sel(&self) -> QString;

        /// Where strip `round`, measured `w` by `h` physical pixels for a keyboard at `size`, goes clear of `clear` (a
        /// JSON list of our windows' boxes in physical pixels, or null): a JSON point in physical pixels, or null.
        #[qinvokable]
        fn sel_at(&self, round: i64, w: f64, h: f64, size: f64, clear: &QString) -> QString;

        /// A click on keycap `chip`, an id from `sel`, of the strip of round `round`.
        #[qinvokable]
        fn sel_act(&self, round: i64, chip: &QString);

        /// The ticked strip of round `round` has faded out, so the hub forgets it.
        #[qinvokable]
        fn sel_faded(&self, round: i64);

        /// The settings or face changed: read everything again.
        #[qsignal]
        fn settings_changed(self: Pin<&mut Self>);

        /// The keyboard's language changed: read only its texts again.
        #[qsignal]
        fn texts_changed(self: Pin<&mut Self>);

        /// The look changed.
        #[qsignal]
        fn look_changed(self: Pin<&mut Self>);

        /// Other bundled fonts are loaded: pick the families again.
        #[qsignal]
        fn fonts_changed(self: Pin<&mut Self>);

        /// Notices wait for the banner.
        #[qsignal]
        fn notices_waiting(self: Pin<&mut Self>);

        /// A second copy asks to show the keyboard.
        #[qsignal]
        fn show_asked(self: Pin<&mut Self>);

        /// The app stopped the modules: end the UI.
        #[qsignal]
        fn quit_asked(self: Pin<&mut Self>);

        /// The tray icon was clicked; its menu opens from (`x`, `y`), in physical pixels.
        #[qsignal]
        fn tray_clicked(self: Pin<&mut Self>, x: i32, y: i32);

        /// Another window came to the front, so the tray menu closes.
        #[qsignal]
        fn tray_away(self: Pin<&mut Self>);

        /// The pointer overlay's state changed: read `assist_json`.
        #[qsignal]
        fn assist_changed(self: Pin<&mut Self>);

        /// The keyboard's state changed from the bus: it reads it again.
        #[qsignal]
        fn keys_changed(self: Pin<&mut Self>);

        /// The scroll state or its outline changed: read `scroll_json`.
        #[qsignal]
        fn scroll_changed(self: Pin<&mut Self>);

        /// A new chip lane: read `words`.
        #[qsignal]
        fn words_changed(self: Pin<&mut Self>);

        /// The clipboard panel shows a new view or closes: read `clip`.
        #[qsignal]
        fn clip_changed(self: Pin<&mut Self>);

        /// The selection strip shows a new view or hides: read `sel`.
        #[qsignal]
        fn sel_changed(self: Pin<&mut Self>);

        /// The keyboard steps aside for a capture or comes back, already shielded: read `mode_json` again.
        #[qsignal]
        fn aside_asked(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Ui {}
    impl cxx_qt::Initialize for Ui {}
}
