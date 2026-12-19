//! The screens on macOS (P15): each one's room without the menu bar and the Dock, and the pointer, in the desktop's own
//! points. Points are the core's pixels here, so every screen is at 100 %: macOS places windows in points whatever each
//! screen's scale, and one unit for all keeps screens of mixed scales apart.

#[cfg(target_os = "macos")]
pub use mac::MacScreens;

use kx_module_api::ports::{BASE_DPI, Rect, Screen};

/// One screen as `AppKit` gives it: its left edge, its bottom edge from the main screen's bottom, and its size.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Frame {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// A coordinate in whole points.
pub(crate) fn whole(v: f64) -> i32 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "`as` saturates, and gives 0 for NaN."
    )]
    let v = v.round() as i32;
    v
}

/// The free room of each screen, the first the main one, `height` points high, whose top left is the desktop's origin.
fn rooms(height: f64, free: &[Frame]) -> Vec<Screen> {
    let one = |(i, f): (usize, &Frame)| Screen {
        rect: Rect {
            x: whole(f.x),
            y: whole(height - (f.y + f.h)),
            w: whole(f.w),
            h: whole(f.h),
        },
        dpi: BASE_DPI,
        primary: i == 0,
    };
    free.iter().enumerate().map(one).collect()
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{Frame, rooms, whole};
    use crate::mainloop;
    use kx_module_api::ports::{Point, Screen};
    use kx_platform::ui::{Screens, UiError};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSScreen;
    use objc2_core_graphics::CGEvent;

    /// The code of a refusal, as Core Graphics gives none.
    const REFUSED: i32 = 0;

    /// The screens and the pointer of this Mac.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct MacScreens;

    impl Screens for MacScreens {
        fn work_areas(&self) -> Vec<Screen> {
            mainloop::ask(read).unwrap_or_default()
        }

        fn cursor(&self) -> Result<Point, UiError> {
            let now = CGEvent::new(None).ok_or(UiError::Refused(REFUSED))?;
            let at = CGEvent::location(Some(&now));
            Ok(Point {
                x: whole(at.x),
                y: whole(at.y),
            })
        }
    }

    /// Every screen now.
    fn read(main: MainThreadMarker) -> Vec<Screen> {
        let all = NSScreen::screens(main).to_vec();
        let height = all.first().map_or(0.0, |s| s.frame().size.height);
        let free = all.iter().map(|s| s.visibleFrame()).map(|r| Frame {
            x: r.origin.x,
            y: r.origin.y,
            w: r.size.width,
            h: r.size.height,
        });
        rooms(height, &free.collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame from its four numbers.
    fn frame([x, y, w, h]: [f64; 4]) -> Frame {
        Frame { x, y, w, h }
    }

    #[test]
    fn rooms_read_from_the_main_screens_top_left() {
        // A 1440 × 900 main screen with a 25-point menu bar and a 70-point Dock, and one above it to the right.
        let free = [[0.0, 70.0, 1440.0, 805.0], [1440.0, 300.0, 1920.0, 1055.0]].map(frame);
        let got = rooms(900.0, &free);
        let edges: Vec<_> = got
            .iter()
            .map(|s| (s.rect.x, s.rect.y, s.rect.w, s.rect.h))
            .collect();
        assert_eq!(edges, [(0, 25, 1440, 805), (1440, -455, 1920, 1055)]);
        assert_eq!(
            got.iter().map(|s| s.primary).collect::<Vec<_>>(),
            [true, false]
        );
        assert!(got.iter().all(|s| s.dpi == BASE_DPI));
        assert!(rooms(900.0, &[]).is_empty());
    }
}
