//! What changed in the hub, which the bridges redraw on the Qt thread, and the waker that hands it over.

use kx_platform::ui::TrayEvent;

/// What changed, so the bridges redraw on the Qt thread.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Wake {
    /// The `[ui]` settings or the face, and with them the texts: read everything again.
    Settings,
    /// The keyboard's language changed: read only its texts again.
    Texts,
    /// The keys show a layout in another language while the keyboard's texts stay, as under a set `[ui] language`;
    /// QML drew them at the relabel, so nothing is read again.
    Layout,
    /// The look to draw.
    Look,
    /// Notices wait for the banner.
    Notices,
    /// A second copy asks to show the keyboard.
    Show,
    /// A second copy waits for the answer to what it asked: call `caught_up` on the Qt thread.
    Asked,
    /// The app stopped the modules: the UI ends.
    End,
    /// The tray icon heard a click, with where its menu opens, or a click elsewhere.
    Tray(TrayEvent),
    /// The pointer overlay's state changed; no other comes until QML reads it.
    Assist,
    /// A mouse mode, a used latch, the scroll pad or a page turn changed the keyboard: it reads its state again.
    Keys,
    /// The scroll state or its outline changed; no other comes until QML reads it.
    Scroll,
    /// A new chip lane: the top bar reads `words_json` again.
    Words,
    /// The pad turns our open list a page, back or on: call `turn_page` on the Qt thread.
    Page {
        /// Turn back a page.
        back: bool,
    },
    /// The clipboard panel shows a new view or closes; no other comes until QML reads `clip_json`.
    Clip,
    /// The selection strip shows a new view or hides; no other comes until QML reads `sel_json`.
    Sel,
    /// The keyboard steps aside for a capture or comes back: call `shield_aside`, then read the mode again.
    Aside,
}

/// Hands a `Wake` to the Qt thread; it must not block.
pub type Waker = Box<dyn Fn(Wake) + Send + Sync>;
