//! Tests of the open-apps list over a fake desk, and of the icon's colours.

use std::cell::Cell;

use kx_module_api::ports::Pixels;

use super::*;
use crate::window::{Traits, WS_EX_TOOLWINDOW};

/// The rows the tests ask for: more than any test desk holds.
const MOST: usize = 40;

/// Another app's main window, shown and titled.
const APP: Traits = Traits {
    ours: false,
    desktop: false,
    visible: true,
    cloaked: false,
    titled: true,
    iconic: false,
    owned: false,
    ex: 0,
};

/// One window on the fake desk: what it shows, its program's id and its title.
struct Win(Traits, Option<&'static str>, &'static str);

/// A desk of windows, front first, that counts the icons and titles read.
#[derive(Default)]
struct Fake {
    windows: Vec<Win>,
    icons: Cell<usize>,
    titles: Cell<usize>,
}

impl Fake {
    fn new(windows: Vec<Win>) -> Self {
        Self {
            windows,
            ..Self::default()
        }
    }
}

/// A one-pixel icon.
fn dot() -> Pixels {
    Pixels::new(1, 1, vec![1, 2, 3, 4], 1).unwrap()
}

impl Desk for Fake {
    type Window = usize;

    fn windows(&self) -> Vec<usize> {
        (0..self.windows.len()).collect()
    }

    fn traits(&self, window: usize) -> Traits {
        self.windows[window].0
    }

    fn app(&self, window: usize) -> Option<String> {
        self.windows[window].1.map(str::to_owned)
    }

    fn title(&self, window: usize) -> String {
        self.titles.set(self.titles.get() + 1);
        self.windows[window].2.to_owned()
    }

    fn icon(&self, _window: usize) -> Option<Pixels> {
        self.icons.set(self.icons.get() + 1);
        Some(dot())
    }
}

/// The ids and titles of `rows`.
fn named(rows: &[OpenApp]) -> Vec<(&str, &str)> {
    rows.iter()
        .map(|r| (r.id.as_str(), r.title.expose().as_str()))
        .collect()
}

#[test]
fn the_desktop_is_never_an_open_app() {
    let desktop = Traits {
        desktop: true,
        ..APP
    };
    let desk = Fake::new(vec![
        Win(desktop, Some("explorer.exe"), "Program Manager"),
        Win(APP, Some("explorer.exe"), "Documents"),
    ]);
    let rows = open(&desk, MOST);
    assert_eq!(named(&rows), [("explorer.exe", "Documents")]);
}

#[test]
fn the_list_skips_ours_cloaked_untitled_tool_windows_and_dialogs() {
    let desk = Fake::new(vec![
        Win(
            Traits { ours: true, ..APP },
            Some("keyxtend.exe"),
            "Settings",
        ),
        Win(
            Traits {
                cloaked: true,
                ..APP
            },
            Some("calc.exe"),
            "Calculator",
        ),
        Win(
            Traits {
                titled: false,
                ..APP
            },
            Some("shell.exe"),
            "",
        ),
        Win(
            Traits {
                ex: WS_EX_TOOLWINDOW,
                ..APP
            },
            Some("tool.exe"),
            "Palette",
        ),
        Win(Traits { owned: true, ..APP }, Some("edit.exe"), "Save as"),
        Win(APP, Some("edit.exe"), "Notes"),
    ]);
    let rows = open(&desk, MOST);
    assert_eq!(named(&rows), [("edit.exe", "Notes")]);
    assert_eq!(rows[0].icon, Some(dot()));
}

#[test]
fn one_row_per_app_id_the_front_window_wins_case_aside() {
    let desk = Fake::new(vec![
        Win(APP, Some("Notepad.exe"), "front"),
        Win(APP, Some("scrcpy.exe"), "phone"),
        Win(APP, Some("notepad.exe"), "back"),
    ]);
    let rows = open(&desk, MOST);
    assert_eq!(
        named(&rows),
        [("Notepad.exe", "front"), ("scrcpy.exe", "phone")]
    );
    assert_eq!(
        (desk.icons.get(), desk.titles.get()),
        (2, 2),
        "nothing read for a repeat"
    );
}

#[test]
fn a_window_whose_program_the_system_will_not_name_is_left_out() {
    let desk = Fake::new(vec![
        Win(APP, None, "Admin tool"),
        Win(APP, Some("a.exe"), "A"),
    ]);
    assert_eq!(named(&open(&desk, MOST)), [("a.exe", "A")]);
}

#[test]
fn a_minimised_app_is_listed() {
    let desk = Fake::new(vec![Win(
        Traits {
            iconic: true,
            ..APP
        },
        Some("a.exe"),
        "A",
    )]);
    assert_eq!(named(&open(&desk, MOST)), [("a.exe", "A")]);
}

#[test]
fn the_list_stops_at_its_bound_and_reads_icons_only_for_its_rows() {
    const IDS: [&str; 6] = ["a.exe", "b.exe", "c.exe", "d.exe", "e.exe", "f.exe"];
    let desk = Fake::new(IDS.iter().map(|&id| Win(APP, Some(id), id)).collect());
    let rows = open(&desk, 3);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        IDS[..3]
    );
    assert_eq!(desk.icons.get(), 3);
    assert!(open(&desk, 0).is_empty());
}

#[test]
fn nothing_open_lists_nothing() {
    assert!(open(&Fake::default(), MOST).is_empty());
}

#[test]
fn an_icon_side_asked_for_is_kept_up_to_the_largest_icon_and_none_draws_nothing() {
    assert_eq!(icon_side(48), Some(48));
    assert_eq!(icon_side(ICON_MOST_PX), Some(ICON_MOST_PX));
    assert_eq!(
        icon_side(u32::MAX),
        Some(ICON_MOST_PX),
        "a side that would fill memory"
    );
    assert_eq!(icon_side(0), None);
}

/// One pixel as Windows draws it: blue, green, red and an unused byte.
fn bgrx(b: u8, g: u8, r: u8) -> [u8; 4] {
    [b, g, r, 0]
}

#[test]
fn an_opaque_pixel_keeps_its_colour_and_a_clear_one_is_clear() {
    let red = bgrx(0, 0, 255);
    let (black, white) = (
        [red, bgrx(0, 0, 0)].concat(),
        [red, bgrx(255, 255, 255)].concat(),
    );
    let px = pixels(&black, &white, 2, 1).unwrap();
    assert_eq!(px.rgba().expose().as_ref(), [255, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn a_half_clear_pixel_gets_its_alpha_and_its_straight_colour() {
    // Straight (0, 127, 255) at alpha 128, blended over black and over white.
    let (black, white) = (bgrx(128, 64, 0), bgrx(255, 191, 127));
    let px = pixels(&black, &white, 1, 1).unwrap();
    let got = px.rgba().expose();
    let want = [0, 127, 255, 128];
    let near = got.iter().zip(want).all(|(&g, w)| g.abs_diff(w) <= 1);
    assert!(near, "{got:?}, within rounding of {want:?}");
}

#[test]
fn a_pixel_drawn_lighter_on_black_reads_as_opaque() {
    let px = pixels(&bgrx(255, 255, 255), &bgrx(0, 0, 0), 1, 1).unwrap();
    assert_eq!(
        px.rgba().expose().as_ref(),
        [255, 255, 255, 255],
        "an inverted mask pixel"
    );
}

#[test]
fn an_icon_that_draws_nothing_or_does_not_fill_its_size_has_no_pixels() {
    let clear = (bgrx(0, 0, 0), bgrx(255, 255, 255));
    assert!(
        pixels(&clear.0, &clear.1, 1, 1).is_none(),
        "every pixel clear"
    );
    let red = bgrx(0, 0, 255);
    assert!(pixels(&red, &red, 2, 1).is_none(), "one pixel for two");
    assert!(
        pixels(&red, &[red, red].concat(), 1, 1).is_none(),
        "the draws differ"
    );
    assert!(
        pixels(&red[..3], &red[..3], 1, 1).is_none(),
        "not a whole pixel"
    );
}
