//! The Win32 side of the open apps: the window walk, each program's file name, title and icon.

use std::time::{Duration, Instant};

use kx_module_api::ports::Pixels;
use kx_platform::ui::{AppsAsk, OpenApp, OpenApps};
use windows::Win32::Foundation::HWND;

use super::icon;
use super::{Desk, icon_side, open};
use crate::front::app_at;
use crate::window::{Traits, title, top_level, traits};

/// The open apps on Windows: every visible top-level window but ours, by its program's file name.
#[derive(Clone, Copy, Debug, Default)]
pub struct WinApps;

impl OpenApps for WinApps {
    fn list(&self, ask: AppsAsk) -> Vec<OpenApp> {
        let desk = Win32 {
            until: Instant::now() + ask.list_wait,
            each: ask.icon_wait,
            side: icon_side(ask.icon_px),
        };
        open(&desk, ask.most)
    }
}

/// The Win32 calls behind `WinApps`, for one list.
struct Win32 {
    /// Past this time no window is asked for its icon, so a slow app cannot hold the list; a class icon needs no wait.
    until: Instant,
    /// The longest wait for one window's icon; a hung one is skipped at once.
    each: Duration,
    /// The icons' side in physical pixels; `None` draws no icon.
    side: Option<u32>,
}

impl Desk for Win32 {
    type Window = HWND;

    fn windows(&self) -> Vec<HWND> {
        top_level()
    }

    fn traits(&self, window: HWND) -> Traits {
        traits(window)
    }

    fn app(&self, window: HWND) -> Option<String> {
        app_at(window)
    }

    fn title(&self, window: HWND) -> String {
        title(window)
    }

    fn icon(&self, window: HWND) -> Option<Pixels> {
        let left = self.until.saturating_duration_since(Instant::now());
        let wait = (left > Duration::ZERO).then(|| left.min(self.each));
        icon::read(window, wait, self.side?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows and icon side the tests ask for.
    const MOST: usize = 40;
    const PX: u32 = 48;

    /// An ask for at most `most` rows, icons `px` square, at sample waits.
    fn ask(most: usize, px: u32) -> AppsAsk {
        AppsAsk {
            most,
            icon_px: px,
            icon_wait: Duration::from_millis(50),
            list_wait: Duration::from_millis(500),
        }
    }

    #[test]
    fn the_list_has_no_program_of_ours_and_one_row_per_program() {
        let rows = WinApps.list(ask(MOST, PX));
        assert!(rows.len() <= MOST);
        let mut icons = rows.iter().filter_map(|r| r.icon.as_ref());
        assert!(icons.all(|i| (i.width(), i.height()) == (PX, PX)));
        let me = std::env::current_exe().unwrap();
        let me = me.file_name().and_then(|n| n.to_str()).unwrap();
        for (i, row) in rows.iter().enumerate() {
            assert!(
                !row.id.eq_ignore_ascii_case(me),
                "our own program is listed"
            );
            assert!(!row.id.contains(['\\', '/']), "a bare file name");
            let later = &rows[i + 1..];
            assert!(
                !later.iter().any(|r| r.id.eq_ignore_ascii_case(&row.id)),
                "one row each"
            );
        }
    }

    #[test]
    fn a_gone_window_names_no_program_and_has_no_icon() {
        assert_eq!(app_at(HWND::default()), None);
        let wait = ask(MOST, PX).icon_wait;
        assert!(icon::read(HWND::default(), Some(wait), PX).is_none());
    }

    #[test]
    fn a_list_asked_for_no_rows_or_no_icon_side_has_none() {
        assert!(WinApps.list(ask(0, PX)).is_empty());
        let rows = WinApps.list(ask(MOST, 0));
        assert!(rows.iter().all(|r| r.icon.is_none()));
    }
}
