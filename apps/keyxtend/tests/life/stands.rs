//! The copy that is filmed for the book is drawn larger than usual, over the whole app (the gate build alone): its hub and
//! its keyboard put every window where the picture tool foretells it, by that tool's own test
//! (`tools/kx-gates/src/shots/place/heard/stands.rs`), and would not by the scale of the screen itself.

use crate::rig::{Rig, WAIT, hear};
use keyxtend::posed::Drawn;
use kx_module_api::ports::{
    BASE_DPI, ChipsView, Corner, Point, Rect, Screen, SelKind, SelSpot, physical,
};
use kx_platform::ui::Screens;
use kx_platform_fake::FakeScreens;
use kx_ui::Hub;
use serde_json::Value as Json;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use toml::{Table, Value};

/// What the tool foretells in each of its zooms.
const FORETOLD: &str = include_str!("../../../../tools/kx-gates/fixtures/stands.toml");
/// What a window of the file is, by its title's key: the strip of small keys, or the banner, which never shrinks.
const STRIP: &str = "sel.name";
const NOTICE: &str = "window.notice";
/// Those that go by no plate: the menu of the tray's icon by a click, the bubble by the screen's corner.
const MENU: &str = "window.menu";
const BUBBLE: &str = "window.bubble";
/// The dictation bar over the keyboard, and the Voice panel over that bar's room.
const BAR: &str = "window.voice";
const VOICE: &str = "window.voice-panel";

/// Where the app has the windows of one zoom.
#[derive(Debug, PartialEq)]
struct Stands {
    keyboard: Point,
    /// The corner of Settings and its size in whole units, where that opens.
    settings: Option<[i32; 4]>,
    /// The corner of each that comes up by itself, and the share of its size it takes.
    pops: Vec<(Point, f64)>,
}

/// One zoom of the file.
struct Zoom(Table);

impl Zoom {
    /// The number `key`.
    fn num(&self, key: &str) -> f64 {
        num(&self.0[key])
    }

    /// The dots per inch, or percent, `key`.
    fn whole(&self, key: &str) -> u32 {
        self.0[key].as_integer().unwrap().try_into().unwrap()
    }

    /// The windows that come up by themselves.
    fn pops(&self) -> &[Value] {
        self.0["pop"].as_array().unwrap()
    }

    /// Where the tool has everything.
    fn foretold(&self) -> Stands {
        let Rect { x, y, .. } = rect(&self.0["keyboard"]);
        Stands {
            keyboard: Point { x, y },
            settings: self.0.get("settings").map(|s| {
                let ([w, h], [x, y]) = (ints(&s[0]), ints(&s[1]));
                [x, y, w, h]
            }),
            pops: self.pops().iter().map(|p| (point(&p["at"]), 1.0)).collect(),
        }
    }

    /// The screen, or what a copy drawn as large as here hears of it, where its keyboard may hang past it as `past` says.
    fn screens(&self, past: Option<[i32; 2]>) -> Arc<dyn Screens> {
        let screen = self.screen(self.whole("dpi"));
        let screens = Arc::new(FakeScreens::new(vec![screen], Point { x: 0, y: 0 }));
        match past {
            Some(past) => Arc::new(Drawn {
                screens,
                percent: self.whole("percent"),
                past,
            }),
            None => screens,
        }
    }

    /// The tool's screen at `dpi`.
    fn screen(&self, dpi: u32) -> Screen {
        Screen {
            rect: rect(&self.0["screen"]),
            dpi,
            primary: true,
        }
    }

    /// Where the app has everything on `screens`, with the tool's settings and a strip's text on a screen of `dpi`.
    fn stands(&self, screens: Arc<dyn Screens>, dpi: u32) -> Stands {
        let rig = Rig::new();
        std::fs::write(rig.files().settings, self.settings()).unwrap();
        let mut boot = rig.load_on(screens);
        boot.start().unwrap();
        let (_ear, views) = hear::<ChipsView>(&boot.kernel.bus());
        let hub = &*boot.hub;
        let window = rect(&self.0["keyboard"]);
        let _ = hub.placed(window, self.num("over"));
        let keyboard = at(hub);
        let plate = self.plate(hub, keyboard);
        let pops = self.pops().iter().enumerate().map(|(n, pop)| {
            let size = self.num("size");
            let [w, h] = nums(&pop["size"]).map(|v| v * size);
            match pop["on"].as_str().unwrap() {
                STRIP => {
                    rig.sel.focus(marked(n, rect(&pop["by"]), self.screen(dpi)));
                    let [w, h] = [w, h].map(|v| physical(v, dpi));
                    let round = i64::from(shown(&views));
                    (hub.sel_at(round, w, h, size, &[window]).unwrap(), 1.0)
                }
                NOTICE => (hub.pop_at(Some(plate), None, w, h).unwrap(), 1.0),
                MENU | BUBBLE => (corner(hub, pop, keyboard), 1.0),
                BAR => (hub.voice_at(Some(plate), w, h).unwrap(), 1.0),
                VOICE => {
                    let room = nums(&pop["room"]).map(|v| v * size);
                    let f = hub.voice_panel_at(Some(plate), room, w, h).unwrap();
                    (Point { x: f.x, y: f.y }, f.fit)
                }
                _ => {
                    let f = hub.pop_fit(Some(plate), None, w, h).unwrap();
                    (Point { x: f.x, y: f.y }, f.fit)
                }
            }
        });
        Stands {
            keyboard,
            settings: self.window(hub, plate),
            pops: pops.collect(),
        }
    }

    /// Where Settings opens beside `plate`, in a zoom that opens it.
    fn window(&self, hub: &Hub, plate: Rect) -> Option<[i32; 4]> {
        let [w, h] = nums(&self.0.get("settings")?[0]);
        hub.settings_width(w);
        let at = hub.settings_place(Some(plate), w, h)?;
        let [w, h] = [at.w, at.h].map(|v| physical(v, BASE_DPI));
        Some([at.x, at.y, w, h])
    }

    /// The keyboard's plate as the page tells it: at `at` and as large as Qt draws it.
    fn plate(&self, hub: &Hub, at: Point) -> Rect {
        let board: Json = serde_json::from_str(&hub.board_json()).unwrap();
        let side = |side: &str| board["plate"][side].as_f64().unwrap();
        Rect {
            x: at.x,
            y: at.y,
            w: physical(side("w"), self.whole("heard")),
            h: physical(side("h"), self.whole("heard")),
        }
    }

    /// The settings file that the tool starts the copy with, as far as it says where things go.
    fn settings(&self) -> String {
        let Rect { x, y, .. } = rect(&self.0["keyboard"]);
        let (size, block) = (self.num("size"), &self.0["side"]);
        let board = format!(
            "[keyboard]\nplaced = true\nx = {x}\ny = {y}\nsize = {size:?}\nside = {block}\n"
        );
        let window = self.0.get("settings").map(|s| {
            let [x, y] = ints(&s[1]);
            format!("[ui]\nsettings_placed = true\nsettings_x = {x}\nsettings_y = {y}\n")
        });
        board + &window.unwrap_or_default()
    }
}

/// Where the app has `pop`, the tray icon's menu or the bubble of the keyboard at `keyboard`.
fn corner(hub: &Hub, pop: &Value, keyboard: Point) -> Point {
    if pop["on"].as_str() == Some(BUBBLE) {
        return hub.bubble_at(keyboard, Corner::Right).unwrap();
    }
    let Rect { x, y, .. } = rect(&pop["by"]);
    let [w, h] = nums(&pop["size"]);
    hub.menu_at(Point { x, y }, w, h).unwrap()
}

/// The number in `value`, whole or not.
fn num(value: &Value) -> f64 {
    let whole = || i32::try_from(value.as_integer().unwrap()).unwrap().into();
    value.as_float().unwrap_or_else(whole)
}

/// The numbers in `value`.
fn nums<const N: usize>(value: &Value) -> [f64; N] {
    let all: Vec<f64> = value.as_array().unwrap().iter().map(num).collect();
    all.try_into().unwrap()
}

/// They as whole ones.
fn ints<const N: usize>(value: &Value) -> [i32; N] {
    nums(value).map(|v| physical(v, BASE_DPI))
}

fn point(value: &Value) -> Point {
    let [x, y] = ints(value);
    Point { x, y }
}

fn rect(value: &Value) -> Rect {
    let [x, y, w, h] = ints(value);
    Rect { x, y, w, h }
}

/// Where the keyboard keeps its window.
fn at(hub: &Hub) -> Point {
    let state: Json = serde_json::from_str(&hub.state_json()).unwrap();
    let side = |side: &str| state["at"][side].as_i64().unwrap().try_into().unwrap();
    Point {
        x: side("x"),
        y: side("y"),
    }
}

/// The marked words `line` in the box `n` on `screen`.
fn marked(n: usize, line: Rect, screen: Screen) -> SelSpot {
    SelSpot {
        box_id: n.try_into().unwrap(),
        kind: SelKind::Editable,
        selected: true,
        first: Some(line),
        last: Some(line),
        caret: None,
        screen,
        unplaced: false,
        offset: None,
    }
}

/// The round of the next strip.
fn shown(views: &Receiver<ChipsView>) -> u32 {
    loop {
        if let ChipsView::Shown { round, .. } = views.recv_timeout(WAIT).unwrap() {
            return round;
        }
    }
}

#[test]
fn every_window_of_the_copy_that_is_filmed_stands_where_the_picture_tool_foretells_it() {
    let all: Table = FORETOLD.parse().unwrap();
    for zoom in all["stand"].as_array().unwrap() {
        let zoom = Zoom(zoom.as_table().unwrap().clone());
        let (name, want) = (&zoom.0["zoom"], zoom.foretold());
        let (own, heard) = (zoom.whole("dpi"), zoom.whole("heard"));
        let past = ints(&zoom.0["past"]);
        let drawn = zoom.screens(Some(past));
        assert_eq!(drawn.work_areas()[0].dpi, heard, "{name}");
        assert_eq!(zoom.stands(drawn, heard), want, "{name}");
        // As it was before the copy heard of its scale, and with no room past the screen's edge.
        if !want.pops.is_empty() {
            let old = zoom.stands(zoom.screens(None), own);
            assert_ne!(old.pops, want.pops, "{name}");
        }
        if past != [0, 0] {
            let moved = zoom.stands(zoom.screens(Some([0, 0])), heard);
            assert_ne!(moved.keyboard, want.keyboard, "{name}");
        }
    }
}
