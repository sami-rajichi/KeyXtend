//! The screens as a copy that Qt draws larger for the book's pictures must hear of them. Qt alone knows of that factor,
//! while the hub works out by the screen's own scale where a panel or a menu goes and how large the keyboard is.

use kx_module_api::ports::{Point, Screen};
use kx_platform::ui::{Screens, UiError};
use std::sync::Arc;

/// The percent of its usual size that draws nothing larger.
const USUAL: u32 = 100;

/// The system's screens at the scale that this copy is drawn at.
pub struct Drawn {
    /// The system's own.
    pub screens: Arc<dyn Screens>,
    /// How large the copy is drawn, in percent of its usual size.
    pub percent: u32,
    /// How far its keyboard hangs past the right and the lower edge of the primary screen's work area, in pixels, which
    /// the product's own never does.
    pub past: [i32; 2],
}

impl Drawn {
    /// `screen` as this copy must hear of it.
    fn told(&self, mut screen: Screen) -> Screen {
        screen.dpi = (screen.dpi * self.percent + USUAL / 2) / USUAL;
        if screen.primary {
            let [right, down] = self.past;
            screen.rect.w = screen.rect.w.saturating_add(right);
            screen.rect.h = screen.rect.h.saturating_add(down);
        }
        screen
    }
}

impl Screens for Drawn {
    fn work_areas(&self) -> Vec<Screen> {
        let own = self.screens.work_areas().into_iter();
        own.map(|screen| self.told(screen)).collect()
    }

    fn cursor(&self) -> Result<Point, UiError> {
        self.screens.cursor()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::Rect;

    struct Two;

    impl Screens for Two {
        fn work_areas(&self) -> Vec<Screen> {
            let screen = |x, primary| Screen {
                rect: Rect {
                    x,
                    y: 0,
                    w: 1920,
                    h: 1020,
                },
                dpi: 120,
                primary,
            };
            vec![screen(0, true), screen(1920, false)]
        }

        fn cursor(&self) -> Result<Point, UiError> {
            Ok(Point { x: 7, y: 9 })
        }
    }

    #[test]
    fn a_copy_drawn_larger_hears_that_scale_and_room_for_a_keyboard_that_hangs() {
        let heard = |percent, past| {
            let screens = Arc::new(Two);
            Drawn {
                screens,
                percent,
                past,
            }
        };
        assert_eq!(heard(100, [0; 2]).work_areas(), Two.work_areas());
        let larger = heard(130, [40, 25]).work_areas();
        let sides = |s: &Screen| (s.rect.w, s.rect.h, s.dpi);
        assert_eq!(sides(&larger[0]), (1960, 1045, 156));
        assert_eq!(sides(&larger[1]), (1920, 1020, 156), "only the primary one");
        assert_eq!(heard(114, [0; 2]).work_areas()[0].dpi, 137, "a whole one");
        assert_eq!(heard(130, [0; 2]).cursor(), Two.cursor());
    }
}
