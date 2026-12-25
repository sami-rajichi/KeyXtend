//! The `[ui]` checks of each timing, count and window key against its range in `settings.rs`.

use super::{
    APP_ICON_WAIT_MS, APP_LIST_WAIT_MS, APPLY_MS, BAR_TWICE, BUFFER_POOL_BYTES, DEVICE_REBUILDS,
    DEVICE_RETRY_MS, END_WAIT_MS, FRAME_LATENCY, GIVE_BACK_MS, GUARD_DELAY_MS, GUARD_TRIES,
    KILL_WAIT_MS, LIFT_MAX, LIFT_WINDOW_S, OPEN_APPS, PAGE_ROWS, POINTER_GONE_MS, POLL_MS,
    PRESS_FRAME_MS, SEND_TRIES, SEND_WAIT_MS, SOUND_IDLE_MS, SOUND_VOLUME, START_WAIT_MS, TIP_MS,
    TRAY_GRACE_MS, UPDATE_IDLE_MS, UiSettings,
};
use kx_module_api::{SettingsError, refuse_if, within};

impl UiSettings {
    /// The Settings window's write pause and open apps, the guard's lift cap and the hidden bar parts.
    pub(super) fn check_window(&self) -> Result<(), SettingsError> {
        within("apply_ms", self.apply_ms, &APPLY_MS)?;
        within("open_apps", self.open_apps, &OPEN_APPS)?;
        within("app_icon_wait_ms", self.app_icon_wait_ms, &APP_ICON_WAIT_MS)?;
        within("app_list_wait_ms", self.app_list_wait_ms, &APP_LIST_WAIT_MS)?;
        within("lift_max", self.lift_max, &LIFT_MAX)?;
        within("lift_window_s", self.lift_window_s, &LIFT_WINDOW_S)?;
        let hidden = &self.bar_hide;
        let twice = (hidden.iter().enumerate()).any(|(i, p)| hidden[..i].contains(p));
        refuse_if(twice, BAR_TWICE)
    }

    /// Every timing and count lies in its range.
    pub(super) fn check_numbers(&self) -> Result<(), SettingsError> {
        within("tip_ms", self.tip_ms, &TIP_MS)?;
        within("pointer_gone_ms", self.pointer_gone_ms, &POINTER_GONE_MS)?;
        within("poll_ms", self.poll_ms, &POLL_MS)?;
        within("guard_delay_ms", self.guard_delay_ms, &GUARD_DELAY_MS)?;
        within("guard_tries", self.guard_tries, &GUARD_TRIES)?;
        within("send_tries", self.send_tries, &SEND_TRIES)?;
        within("send_wait_ms", self.send_wait_ms, &SEND_WAIT_MS)?;
        within("end_wait_ms", self.end_wait_ms, &END_WAIT_MS)?;
        within("kill_wait_ms", self.kill_wait_ms, &KILL_WAIT_MS)?;
        within("start_wait_ms", self.start_wait_ms, &START_WAIT_MS)?;
        within("tray_grace_ms", self.tray_grace_ms, &TRAY_GRACE_MS)?;
        within("device_rebuilds", self.device_rebuilds, &DEVICE_REBUILDS)?;
        within("device_retry_ms", self.device_retry_ms, &DEVICE_RETRY_MS)?;
        within("frame_latency", self.frame_latency, &FRAME_LATENCY)?;
        within("update_idle_ms", self.update_idle_ms, &UPDATE_IDLE_MS)?;
        within(
            "buffer_pool_bytes",
            self.buffer_pool_bytes,
            &BUFFER_POOL_BYTES,
        )?;
        within("clip_give_back_ms", self.clip_give_back_ms, &GIVE_BACK_MS)?;
        within(
            "settings_give_back_ms",
            self.settings_give_back_ms,
            &GIVE_BACK_MS,
        )?;
        within("snip_give_back_ms", self.snip_give_back_ms, &GIVE_BACK_MS)?;
        within("press_frame_ms", self.press_frame_ms, &PRESS_FRAME_MS)?;
        within("sound_volume", self.sound_volume, &SOUND_VOLUME)?;
        within("sound_idle_ms", self.sound_idle_ms, &SOUND_IDLE_MS)?;
        within("page_rows", self.page_rows, &PAGE_ROWS)
    }
}
