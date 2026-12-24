//! Where the parts of the test build's keyboard lie that are no key of its board: the buttons of its bar, the resize corner,
//! the round pad with its arrows and Stop, and the keys of its shortcuts layer, whose pages cover the side block.

use std::collections::BTreeMap;

use kx_mod_keyboard::geom::{Area, Board, side_area};
use kx_mod_keyboard::view::DPAD_NAME as PAD;
use kx_mod_keyboard::{
    BoardSpec, ID as KEYBOARD, KeyKind, KeyboardSettings, LayerCell, Role, SPEC,
};
use kx_settings::peek_section;
use kx_theme::Shape;
use toml::Table;

use crate::board;

mod pad;

use pad::Pad;
pub use pad::STOP;

/// The button at the bar's left end, by its UI Automation id, and those at its right end, from there; the one for light or
/// dark has two names, of which one shows.
const GRIP: &str = "bar.grip";
const RIGHT: [&[&str]; 9] = [
    &["bar.close"],
    &["bar.minimise"],
    &["bar.bigger"],
    &["size.l"],
    &["size.m"],
    &["size.s"],
    &["bar.smaller"],
    &["bar.mode", "bar.mode_on"],
    &["words.menu"],
];
/// The resize corner, whose middle is the plate's lower right corner.
const CORNER: &str = "bar.corner";

/// Those parts, in units at size 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Extra {
    /// The buttons and the corner, each as large as it is.
    round: BTreeMap<&'static str, Area>,
    /// The round pad without a gap around it, where the side block shows.
    pad: Option<Pad>,
    /// The layer's pages, where it does: each key's cell by its id.
    pages: Vec<BTreeMap<String, Area>>,
    /// What of the side block any of them covers: its keys and the pad.
    under: Vec<String>,
}

impl Extra {
    /// Those of `board`, drawn from `spec` with the sizes in `shape`, and with the pages that `settings` or else the product
    /// gives the layer.
    pub fn new(
        (spec, board): (&BoardSpec, &Board),
        shape: &Shape,
        settings: &Table,
    ) -> Result<Self, String> {
        let own: KeyboardSettings = peek_section(Some(settings), KEYBOARD, &SPEC)
            .map_err(|e| format!("the keyboard's settings: {e}"))?;
        let side = !spec.side.is_empty();
        let pages = board::layer_cells(&own.shortcut_pages)?.into_iter();
        let pages = pages.filter(|_| side);
        let cells = |page: Vec<LayerCell>| {
            let each = page.into_iter();
            each.map(|c| (c.key.id(), side_area(spec, c.cell, 1.0)))
                .collect()
        };
        let under = board.keys.iter();
        let under = under.filter(|k| k.kind == KeyKind::Act && k.role != Role::Layer);
        Ok(Self {
            round: round(board, shape),
            pages: pages.map(cells).collect(),
            under: under
                .map(|k| k.id.clone())
                .chain(pad::IDS.iter().map(ToString::to_string))
                .chain([PAD.to_string()])
                .collect(),
            pad: side.then(|| Pad::new(board.dpad, shape)),
        })
    }

    /// Their ids.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        let keys = self.pages.iter().flat_map(BTreeMap::keys);
        let round = self.round.keys().copied();
        let pad = self
            .pad
            .iter()
            .flat_map(|_| [PAD].into_iter().chain(pad::IDS));
        round.chain(pad).chain(keys.map(String::as_str))
    }

    /// How many pages the layer has.
    pub fn pages(&self) -> usize {
        self.pages.len()
    }

    /// `id` is a key of the layer.
    pub fn layered(&self, id: &str) -> bool {
        self.pages.iter().any(|p| p.contains_key(id))
    }

    /// The keyboard draws `id` while the layer shows its page `page`, or none.
    pub fn draws(&self, id: &str, page: Option<usize>) -> bool {
        match page.and_then(|n| self.pages.get(n)) {
            Some(keys) if self.layered(id) => keys.contains_key(id),
            Some(_) => !self.under.iter().any(|k| k == id),
            None => !self.layered(id),
        }
    }

    /// The box of `id`; the pad and a key of the layer as they lie with `gap` units between caps.
    pub fn at(&self, id: &str, gap: f64) -> Option<Area> {
        let of = self.pad.as_ref();
        let pad = of.filter(|_| id == PAD).map(|p| p.cell);
        let key = || pad.or_else(|| self.pages.iter().find_map(|p| p.get(id)).copied());
        let round = self.round.get(id).copied();
        let part = || of.and_then(|p| p.part(id, gap));
        round
            .or_else(|| key().map(|cell| cell.grow(-gap / 2.0)))
            .or_else(part)
    }
}

/// The bar's buttons and the corner on `board` with the sizes in `shape`.
fn round(board: &Board, shape: &Shape) -> BTreeMap<&'static str, Area> {
    let [w, h] = shape.bar.button_px.map(f64::from);
    let (bar, step) = (board.bar, w + f64::from(shape.bar.gap_px));
    let button = |x| Area {
        x,
        y: bar.y + (bar.h - h) / 2.0,
        w,
        h,
    };
    let mut all = BTreeMap::from([(GRIP, button(bar.x))]);
    let mut x = bar.x + bar.w - w;
    for names in RIGHT {
        all.extend(names.iter().map(|name| (*name, button(x))));
        x -= step;
    }
    let side = f64::from(shape.extra.corner_px[0]);
    let corner = Area {
        x: board.plate.w - side / 2.0,
        y: board.plate.h - side / 2.0,
        w: side,
        h: side,
    };
    all.insert(CORNER, corner);
    all
}

#[cfg(test)]
mod tests {
    use kx_mod_keyboard::board;
    use kx_theme::Themes;

    use super::*;

    /// The product's own names of these parts.
    const BAR: &str = include_str!("../../../../../crates/kx-ui/qml/TopBar.qml");
    const CORNERS: &str = include_str!("../../../../../crates/kx-ui/qml/Corner.qml");
    const ICONS: &str = include_str!("../../../../../crates/kx-ui/qml/icons.js");
    const WORDS: &str = include_str!("../../../../../crates/kx-ui/qml/WordNames.qml");
    const KEYS: &str = include_str!("../../../../../crates/kx-ui/src/i18n/keys.rs");

    fn shipped() -> Extra {
        let spec = BoardSpec::shipped().expect("the board");
        let shape = Themes::shipped().expect("themes").shape;
        Extra::new((&spec, &board(&spec, 0.0, 1.0)), &shape, &Table::new()).expect("its parts")
    }

    #[test]
    fn the_bars_buttons_are_named_as_the_product_names_them() {
        for id in shipped().ids().filter(|id| id.starts_with("bar.")) {
            let (_, part) = id.split_once('.').expect("a group and a part");
            let quoted = format!("\"{part}\"");
            let all = [BAR, CORNERS, ICONS];
            assert!(all.iter().any(|t| t.contains(&quoted)), "{id}");
        }
        assert!(BAR.contains("uid(\"size\", says.id)") && KEYS.contains("[\"s\", \"m\", \"l\"]"));
        assert!(WORDS.contains("group: \"words\"") && WORDS.contains("menu: \"menu\""));
    }

    #[test]
    fn the_bar_is_laid_out_from_both_ends_and_the_corner_hangs_over_the_plates() {
        let all = shipped();
        let at = |id: &str| {
            let r = all.at(id, 4.0).expect(id);
            [r.x, r.y, r.w, r.h].map(|v| (v * 100.0).round() / 100.0)
        };
        assert_eq!(at("bar.grip"), [7.0, 7.0, 24.0, 22.0]);
        assert_eq!(at("bar.close"), [639.78, 7.0, 24.0, 22.0]);
        assert_eq!(at("bar.minimise")[0], 611.78);
        assert_eq!(at("size.s")[0], 499.78);
        assert_eq!(at("bar.mode"), at("bar.mode_on"));
        assert_eq!(at("words.menu")[0], 415.78);
        assert_eq!(at("bar.corner"), [660.78, 186.0, 20.0, 20.0]);
        let pad = board(&BoardSpec::shipped().expect("the board"), 4.0, 1.0).dpad;
        assert_eq!(all.at("key.dpad", 4.0), Some(pad));
        assert_eq!(all.at("none", 4.0), None);
    }

    #[test]
    fn a_page_of_shortcuts_takes_the_place_of_the_side_blocks_keys() {
        let all = shipped();
        assert_eq!(all.pages(), 3);
        for (id, shows) in [
            ("rclick", [true, false, false]),
            ("key.dpad", [true, false, false]),
            ("shortcuts", [true, true, true]),
            ("space", [true, true, true]),
            ("sc-copy", [false, true, false]),
            ("sc-switch-app", [false, false, true]),
            ("layer-next", [false, true, true]),
            ("bar.close", [true, true, true]),
        ] {
            let pages = [None, Some(0), Some(1)];
            assert_eq!(pages.map(|p| all.draws(id, p)), shows, "{id}");
        }
        let copy = all.at("sc-copy", 4.0).expect("a key");
        assert_eq!((copy.x, copy.y, copy.h), (545.0, 36.0, 27.0));
        assert!(all.layered("sc-print") && !all.layered("rclick"));
    }
}
