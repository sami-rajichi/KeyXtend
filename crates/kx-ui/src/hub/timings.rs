//! The timings, button tips, paging, press frame, frame log, top-bar parts and the give-back waits after the clipboard
//! panel and the Settings window go, which QML reads as one JSON.

use super::{Hub, json};
use crate::settings::{BarPart, PressFrame};
use serde::Serialize;

/// The timings, button tips, paging, press frame, frame log, top-bar parts and give-back waits QML reads, as JSON.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QmlSettings {
    tip_ms: u64,
    /// Buttons show their tips (`[ui] tips`): the one flag beside the tip time that every tip follows.
    tips: bool,
    poll_ms: u64,
    guard_delay_ms: u64,
    tray_grace_ms: u64,
    page_rows: usize,
    press_frame: PressFrame,
    press_frame_ms: u64,
    frame_log: bool,
    bar: Bar,
    /// The wait after the clipboard panel's windows go before its freed memory goes back (ADR-0023).
    clip_give_back_ms: u64,
    /// The wait after the Settings window closes before its freed memory goes back.
    settings_give_back_ms: u64,
    /// The wait after Snip's windows go before their freed memory goes back.
    snip_give_back_ms: u64,
}

/// The top-bar parts that show, as Settings' Keyboard parts page leaves them.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Bar {
    sizes: bool,
    mode: bool,
    word_menu: bool,
}

impl Hub {
    /// The timings, button tips, paging, press frame, frame log, top-bar parts and give-back waits QML reads, as JSON;
    /// the language comes apart, in `lang_json`.
    #[must_use]
    pub fn settings_json(&self) -> String {
        let s = self.settings();
        let shows = |part| !s.bar_hide.contains(&part);
        json(&QmlSettings {
            tip_ms: s.tip_ms,
            tips: s.tips,
            poll_ms: s.poll_ms,
            guard_delay_ms: s.guard_delay_ms,
            tray_grace_ms: s.tray_grace_ms,
            page_rows: s.page_rows,
            press_frame: s.press_frame,
            press_frame_ms: s.press_frame_ms,
            frame_log: s.frame_log,
            bar: Bar {
                sizes: shows(BarPart::Sizes),
                mode: shows(BarPart::Mode),
                word_menu: shows(BarPart::WordMenu),
            },
            clip_give_back_ms: s.clip_give_back_ms,
            settings_give_back_ms: s.settings_give_back_ms,
            snip_give_back_ms: s.snip_give_back_ms,
        })
    }

    /// The rows on a page of a list, `[ui] page_rows`.
    #[must_use]
    pub fn page_rows(&self) -> u8 {
        u8::try_from(self.lock().settings.page_rows).unwrap_or(u8::MAX)
    }
}
