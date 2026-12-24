//! What only the app sees, since it alone depends on every crate: the board, the shortcuts layer, the modules, voice
//! typing's options and the language key's designs have their texts in every language, the shortcuts agree with the
//! Windows table, the board's icons resolve, every paint names tokens each theme has, the Next key holds the most
//! pages' dots, every character key has its scan code in the layouts table, a size, a buffer pool or the shortcut pages
//! past a rule go back to their default, the stage puts Qt's QML where the app pins it, the worker where the platform
//! starts it and the notices where About opens them, the longest word with chips fits the keyboard's text cap, the
//! clipboard's settings fit the worker's frames, each settings row a system hides is a real one, and both programs keep
//! crash reports private first.

#![allow(
    clippy::unwrap_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

// The clipboard is an optional module.
#[cfg(feature = "mod-clipboard")]
mod clip;
mod crash;
mod dots;
#[path = "../common/fakes.rs"]
mod fakes;
mod icons;
// The Linux adapter serves its shortcut table on Linux only.
#[cfg(target_os = "linux")]
mod linux_shortcuts;
// The macOS adapter serves its shortcut table on macOS only.
#[cfg(target_os = "macos")]
mod mac_shortcuts;
mod names;
mod pages;
mod paint;
mod pool;
mod rows;
mod scans;
// The Windows adapter serves its shortcut table on Windows only.
#[cfg(windows)]
mod shortcuts;
mod sizes;
mod stage;
mod texts;
// Predict is an optional module.
#[cfg(feature = "mod-predict")]
mod words;

use kx_mod_keyboard::view::{BoardView, board_view, with_layer};
use kx_mod_keyboard::{BoardSpec, KeyboardSettings, LangKey, Layer, SPEC};
use kx_module_api::HostOs;
use kx_module_api::ports::ShortcutId;
use std::collections::HashSet;

/// Every design of the language key.
fn designs() -> [LangKey; 3] {
    // Exhaustive on purpose: a new design stops this building until it is listed here.
    let listed = |d: LangKey| match d {
        LangKey::Carousel | LangKey::Cycle | LangKey::List => d,
    };
    [LangKey::Carousel, LangKey::Cycle, LangKey::List].map(listed)
}

/// The shipped board at its default size on `host`, with the language key in `design`.
fn board(design: LangKey, host: HostOs) -> BoardView {
    let spec = BoardSpec::shipped().unwrap();
    let mut settings: KeyboardSettings = SPEC.defaults_as().unwrap();
    settings.lang_key = design;
    board_view(&spec, &settings, settings.size, host)
}

/// The owner's shortcut pages, the default.
fn pages() -> Vec<Vec<ShortcutId>> {
    SPEC.defaults_as::<KeyboardSettings>()
        .unwrap()
        .shortcut_pages
}

/// The board on each system with the language key in `design`: the layer hidden, then shown on each of its pages.
fn views(design: LangKey) -> Vec<BoardView> {
    HostOs::ALL
        .into_iter()
        .flat_map(|host| hosted(design, host))
        .collect()
}

/// The board on `host` with the language key in `design`, the layer hidden, then shown on each of its pages.
fn hosted(design: LangKey, host: HostOs) -> Vec<BoardView> {
    let spec = BoardSpec::shipped().unwrap();
    let pages = pages();
    let known: HashSet<ShortcutId> = pages.iter().flatten().cloned().collect();
    let mut layer = Layer::new(spec.layer_grid(), &pages, &known);
    let mut views = vec![board(design, host)];
    layer.toggle();
    for _ in &pages {
        let mut view = board(design, host);
        with_layer(&mut view, &spec, &layer, &[]);
        views.push(view);
        layer.next_page();
    }
    views
}
