//! The primary screen as Windows describes it.

use kx_platform_windows::screen;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
};

use super::Screen;
use crate::shots::area;
use crate::win::size32;

/// The primary screen, whose upper left corner is the desktop's zero.
#[allow(unsafe_code, reason = "A plain query into a local with its size set.")]
pub fn primary() -> Result<Screen, String> {
    let mut info = MONITORINFO {
        cbSize: size32::<MONITORINFO>(),
        ..Default::default()
    };
    // SAFETY: a plain query into a local whose size is set.
    let known = unsafe {
        let monitor = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        GetMonitorInfoW(monitor, &raw mut info)
    };
    if !known.as_bool() {
        return Err("Windows does not describe the screen".into());
    }
    Ok(Screen {
        all: area::from_win(&info.rcMonitor),
        work: area::from_win(&info.rcWork),
        dpi: screen::dpi_of(&info.rcMonitor),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_primary_screen_starts_at_zero_and_holds_its_work_area() {
        let s = primary().expect("a screen");
        assert_eq!((s.all.x, s.all.y), (0, 0));
        assert!(area::holds(s.all, s.work) && s.dpi >= 96, "{s:?}");
    }
}
