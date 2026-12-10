//! The `[clipboard]` check: each range, the pairs' order, the media worker's room, and the lists and the separator.

use kx_module_api::ports::{MB, RGBA_BYTES};
use kx_module_api::{Settings, SettingsError, refuse_if, within};

use super::{
    APP_CHARS, BACK_CHARS, CHECK_MS, CLEAR_FOLLOW_S, ClipSettings, JOIN_BREAKS, JOIN_RULE_CHARS,
    KEEP_DAYS, MAX_ENTRIES, MAX_ENTRY_MB, MAX_MB, MAX_PIXELS, MEDIA_MS, MIN_FREE_MB, OPEN_MS,
    PASTE_GAP_MS, PASTE_WAIT_MS, POLL_MS, PREVIEW_CHARS, PREVIEW_PX, QUEUE_COPIES, READ,
    RESTART_MAX_MS, RESTART_MS, SAVE_MS, SEARCH_CHARS, SKIP_APPS, TAKE_WAIT_MS, THUMB_PX,
    TITLE_CHARS, WORKER_BASE_MB, WORKER_IDLE_S, WORKER_MB,
};

/// The line and paragraph separators, which `char::is_control` lets through.
const BREAKS: [char; 2] = ['\u{2028}', '\u{2029}'];

/// Why a list or a pair was refused.
const BAD_APP: &str = "skip_apps must each be an app id on one line";
const BAD_RULE: &str = "join_rule must be one line within its length";
const BAD_POLL: &str = "poll_ms must not pass open_ms";
const BAD_RESTART: &str = "restart_ms must not pass restart_max_ms";
const BAD_WORKER: &str =
    "worker_mb must hold the largest entry as it is read, a preview or its DIB, and the worker";

impl ClipSettings {
    /// The history's ranges.
    fn check_history(&self) -> Result<(), SettingsError> {
        within("keep_days", self.keep_days, &KEEP_DAYS)?;
        within("media_days", self.media_days, &KEEP_DAYS)?;
        within("max_entries", self.max_entries, &MAX_ENTRIES)?;
        within("max_mb", self.max_mb, &MAX_MB)?;
        within("min_free_mb", self.min_free_mb, &MIN_FREE_MB)?;
        within("max_entry_mb", self.max_entry_mb, &MAX_ENTRY_MB)?;
        within("clear_follow_s", self.clear_follow_s, &CLEAR_FOLLOW_S)?;
        within("join_breaks", self.join_breaks, &JOIN_BREAKS)?;
        within("paste_gap_ms", self.paste_gap_ms, &PASTE_GAP_MS)?;
        within("paste_wait_ms", self.paste_wait_ms, &PASTE_WAIT_MS)?;
        within("back_chars", self.back_chars, &BACK_CHARS)?;
        within("check_ms", self.check_ms, &CHECK_MS)?;
        within("take_wait_ms", self.take_wait_ms, &TAKE_WAIT_MS)?;
        within("search_chars", self.search_chars, &SEARCH_CHARS)?;
        within("title_chars", self.title_chars, &TITLE_CHARS)?;
        within("preview_chars", self.preview_chars, &PREVIEW_CHARS)?;
        within("save_ms", self.save_ms, &SAVE_MS)
    }

    /// The media worker's, the clipboard waits' and the copy queue's ranges, their pairs' order, and the worker's room.
    fn check_platform(&self) -> Result<(), SettingsError> {
        within("thumb_px", self.thumb_px, &THUMB_PX)?;
        within("preview_px", self.preview_px, &PREVIEW_PX)?;
        within("max_pixels", self.max_pixels, &MAX_PIXELS)?;
        within("media_ms", self.media_ms, &MEDIA_MS)?;
        within("worker_idle_s", self.worker_idle_s, &WORKER_IDLE_S)?;
        within("worker_mb", self.worker_mb, &WORKER_MB)?;
        within("restart_ms", self.restart_ms, &RESTART_MS)?;
        within("restart_max_ms", self.restart_max_ms, &RESTART_MAX_MS)?;
        within("open_ms", self.open_ms, &OPEN_MS)?;
        within("poll_ms", self.poll_ms, &POLL_MS)?;
        within("queue_copies", self.queue_copies, &QUEUE_COPIES)?;
        refuse_if(self.poll_ms > self.open_ms, BAD_POLL)?;
        refuse_if(self.restart_ms > self.restart_max_ms, BAD_RESTART)?;
        refuse_if(
            self.worker_need_mb() > u64::from(self.worker_mb),
            BAD_WORKER,
        )
    }

    /// The memory one ask may need, in MB: `READ` times the largest entry, the larger of a preview's RGBA (which covers
    /// a thumbnail) and the DIB an insert makes of that entry, and `WORKER_BASE_MB`.
    fn worker_need_mb(&self) -> u64 {
        let side = u64::from(self.preview_px);
        let rgba = u64::try_from(RGBA_BYTES).unwrap_or(u64::MAX);
        let preview = side.saturating_mul(side).saturating_mul(rgba).div_ceil(MB);
        let entry = u64::from(self.max_entry_mb);
        READ * entry + preview.max(entry) + WORKER_BASE_MB
    }

    /// The skipped apps and the separator line: each a line of text within its length.
    fn check_texts(&self) -> Result<(), SettingsError> {
        let count = self.skip_apps.len();
        let apps = SKIP_APPS.contains(&count)
            && (self.skip_apps.iter())
                .all(|a| APP_CHARS.contains(&a.chars().count()) && one_line(a));
        refuse_if(!apps, BAD_APP)?;
        let rule = self.join_rule.chars().count() <= JOIN_RULE_CHARS && one_line(&self.join_rule);
        refuse_if(!rule, BAD_RULE)
    }
}

impl Settings for ClipSettings {
    /// Each range, the pairs' order, then the lists, so the parts never get a bad config.
    fn check(&self) -> Result<(), SettingsError> {
        self.check_history()?;
        self.check_platform()?;
        self.check_texts()
    }
}

/// True when `text` holds no line break, Unicode's separators included, or other control character.
fn one_line(text: &str) -> bool {
    !text.chars().any(|c| c.is_control() || BREAKS.contains(&c))
}
