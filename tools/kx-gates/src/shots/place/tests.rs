//! Tests of where the test build's windows go on a common screen, in each zoom of the shipped table.

use kx_mod_keyboard::KeyboardSettings;
use kx_settings::peek_section;

use super::*;
use crate::shots::table::tests::shipped;
use crate::uilook;

/// A screen of 1920 by 1080 pixels at 125 % with a taskbar.
pub const SCREEN: Screen = Screen {
    all: Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    },
    work: Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1020,
    },
    dpi: 120,
};

/// The place in the zoom `zoom` on `screen`.
fn place(zoom: &str, screen: Screen) -> Result<Place, String> {
    let shots = shipped();
    let zoom = shots.zoom.iter().find(|z| z.name == zoom);
    let themes = Themes::shipped().expect("themes");
    Place::new(&shots, zoom.expect("a zoom"), &themes, screen)
}

/// The shipped board's place in the zoom `zoom` on a common screen, for the tests of the other parts too.
pub fn usual(zoom: &str) -> Place {
    place(zoom, SCREEN).expect("fits")
}

#[test]
fn on_a_screen_at_125_percent_the_app_is_drawn_1_6_times_larger_in_the_middle() {
    let p = usual("board");
    assert_eq!((p.percent, p.app), (160, 2.0));
    assert_eq!(
        (p.keyboard.w, p.keyboard.h),
        (1362, 412),
        "670.8 x 196 units and the corner"
    );
    assert_eq!(p.keyboard.x, (1920 - 1362) / 2);
    assert_eq!(p.keyboard.y + p.keyboard.h, 1020 - 48, "with room under it");
    let high = p.keyboard.y - 2 * 48;
    assert_eq!(p.room, area::rect(0, 0, 1920, high), "above its shadow");
}

#[test]
fn every_zoom_of_the_table_is_a_whole_percent_and_draws_as_large_as_it_says() {
    for zoom in &shipped().zoom {
        let p = usual(&zoom.name);
        assert!((p.app - zoom.app).abs() < 1e-9, "{}: {}", zoom.name, p.app);
    }
    assert_eq!(usual("ring").percent, 300);
}

#[test]
fn a_keyboard_larger_than_the_screen_may_hang_over_its_edges_while_its_used_keys_lie_on_it() {
    let p = usual("ring");
    assert_eq!(p.keyboard.x, 0);
    assert!(p.keyboard.w > 1920 && p.keyboard.y + p.keyboard.h > 1080);
    let rclick = p.key("rclick", 4.0).expect("a key");
    assert!(area::holds(SCREEN.work, rclick), "{rclick:?}");
}

#[test]
fn settings_stands_beside_the_keyboard_as_wide_as_its_zoom_asks() {
    for (zoom, wide) in [("panel", 640.0), ("row", 682.0), ("window", 880.0)] {
        let p = usual(zoom);
        let window = p.settings.as_ref().expect("a window").at;
        assert_eq!(window.w, whole(wide * p.app), "{zoom}");
        assert!(area::holds(SCREEN.work, window), "{zoom}: {window:?}");
        assert_eq!(p.keyboard.x, 0, "{zoom}");
        assert_eq!(area::meet(window, p.shaded), None, "{zoom}");
    }
    assert_eq!(usual("keys").settings, None);
}

#[test]
fn the_test_build_is_told_how_large_it_is_and_how_wide_its_settings_opens() {
    let file = std::path::Path::new("pose.toml");
    let args = |zoom, mode| {
        let args = usual(zoom).args(&shipped(), ("--sim", mode), file);
        args.expect("a path").join(" ")
    };
    let keys = "--sim --scale 220 --no-clip-watch --system dark --posed pose.toml";
    assert_eq!(args("keys", "dark"), keys);
    let row =
        "--sim --scale 100 --no-clip-watch --system light --posed pose.toml --settings-width 682";
    assert_eq!(args("row", "light"), row);
}

#[test]
fn a_screen_too_small_or_too_large_in_scale_is_refused() {
    let small = Screen {
        work: area::rect(0, 0, 1300, 700),
        ..SCREEN
    };
    let why = place("board", small).expect_err("small");
    assert!(
        why.contains("zoom board") && why.contains("past the screen"),
        "{why}"
    );
    let why = place("panel", small).expect_err("small");
    assert!(why.contains("zoom panel"), "{why}");
    let large = Screen { dpi: 240, ..SCREEN };
    let why = place("board", large).expect_err("large");
    assert!(why.contains("200 % or less"), "{why}");
}

#[test]
fn the_copys_settings_read_as_the_product_reads_them() {
    let s = shipped();
    for (look, zoom) in s
        .look
        .iter()
        .flat_map(|l| s.zoom.iter().map(move |z| (l, z)))
    {
        let (p, what) = (usual(&zoom.name), format!("{} {}", look.name, zoom.name));
        let (t, (theme, mode)) = (p.settings(&s, zoom, look), zoom.dress(look));
        assert_eq!(uilook::in_table(&t).expect("[ui] reads").theme, theme);
        let mode = zoom.settings.map_or(mode, |_| new_mode());
        assert_eq!(t[UI]["mode"].as_str(), Some(mode), "{what}");
        let note = t[UI]["simple_note"].as_bool();
        assert_eq!(note, Some(false), "{what}: the table's own value stays");
        let kb: KeyboardSettings = section(&t, KEYBOARD, &kx_mod_keyboard::SPEC);
        assert!(kb.placed && (kb.x, kb.y) == (p.keyboard.x, p.keyboard.y));
        assert!((kb.size - zoom.keyboard).abs() < 1e-9, "{what}");
        assert_eq!(kb.side, zoom.side, "{what}");
        let window = p.settings.as_ref().map(|w| i64::from(w.at.x));
        let saved = t[UI].get("settings_x").and_then(toml::Value::as_integer);
        assert_eq!(saved, window, "{what}");
    }
}

#[test]
fn a_zoom_may_have_settings_of_its_own_beside_those_of_every_copy() {
    use kx_mod_predict::{ID, PredictSettings, SPEC};
    let (s, new) = (
        shipped(),
        PredictSettings::from_defaults().expect("defaults"),
    );
    for zoom in &s.zoom {
        let own: PredictSettings =
            section(&usual(&zoom.name).settings(&s, zoom, &s.look[0]), ID, &SPEC);
        if zoom.name == "chips" {
            assert_eq!(own.chips, 3);
            assert!(own.domains.iter().all(|d| d.starts_with("example.")));
            assert_eq!(own.learn, new.learn, "the rest is as shipped");
        } else {
            assert_eq!(own, new, "{}", zoom.name);
        }
    }
}

/// Light or dark as a new copy of the product has it, which is what the table gives its row.
fn new_mode() -> &'static str {
    let text = include_str!("../../../../../crates/kx-ui/defaults.toml");
    let new: Table = text.parse().expect("TOML");
    let mode = new["mode"].as_str().expect("a mode").to_string();
    assert_eq!(shipped().window.mode, mode);
    mode.leak()
}

#[test]
fn a_zoom_has_its_own_look_on_every_ground_or_else_the_grounds() {
    let s = shipped();
    let zoom = |name: &str| s.zoom.iter().find(|z| z.name == name).expect("a zoom");
    let dress = |name| [0, 1].map(|n| zoom(name).dress(&s.look[n]));
    assert_eq!(dress("board"), [("native", "light"), ("et66", "dark")]);
    assert_eq!(dress("dolch-light"), [("dolch", "light"); 2]);
    let wears: Vec<_> = s.zoom.iter().filter_map(|z| z.wears.as_ref()).collect();
    let themes = Themes::shipped().expect("themes").list;
    let all = themes
        .iter()
        .flat_map(|t| kx_theme::Mode::ALL.map(|m| (&*t.look.id, m.key())));
    let all: Vec<_> = all.collect();
    let worn: Vec<_> = wears.iter().map(|w| (&*w.theme, &*w.mode)).collect();
    assert_eq!(worn, all, "each look the product ships");
}

#[test]
fn a_keyboard_without_its_side_block_is_as_much_narrower_and_has_none_of_its_keys() {
    let (whole, narrow) = (usual("board"), usual("narrow"));
    let gone = whole.keyboard.w - narrow.keyboard.w;
    let side = ["rclick", "shortcuts"].map(|id| whole.key(id, 0.0).expect("a key"));
    let side = side[1].x + side[1].w - side[0].x;
    assert!(gone > side && gone < side + 48, "{gone} {side}");
    assert_eq!(narrow.keyboard.h, whole.keyboard.h);
    assert!(
        ["rclick", "key.dpad", "sc-copy"]
            .iter()
            .all(|id| narrow.key(id, 4.0).is_none())
    );
    let ids: Vec<_> = narrow.extra().ids().collect();
    assert!(ids.contains(&"bar.close") && !ids.contains(&"key.dpad"));
    let ends = ["bar.close", "right"].map(|id| narrow.key(id, 0.0).expect("there"));
    assert!(
        ends.iter().all(|r| area::holds(narrow.keyboard, *r)),
        "{ends:?}"
    );
}

/// Section `id` of `t` as its module reads it.
fn section<T: kx_module_api::Settings>(
    t: &Table,
    id: kx_module_api::ModuleId,
    spec: &'static kx_module_api::SettingsSpec,
) -> T {
    peek_section(Some(t), id, spec).expect("a section")
}

#[test]
fn each_named_key_and_the_plate_have_their_whole_box_once() {
    let p = usual("board");
    let id = |id: &str| Spot::Id(id.into());
    let all = Spot::All(vec!["rclick".into(), "grab".into()]);
    let named = [id("grab"), all, Spot::Keyboard, Spot::Badge, id("none")];
    let parts = p.parts(named.into_iter(), 4.0);
    assert_eq!(parts.len(), 4, "{parts:?}");
    let [rclick, grab] = ["rclick", "grab"].map(|k| parts[&id(k)].expect("on the board"));
    assert!(rclick.w > 70 && rclick.h > 50 && area::holds(p.keyboard, rclick));
    assert_eq!(
        (grab.x - rclick.x - rclick.w, grab.y),
        (8, rclick.y),
        "side by side"
    );
    assert_eq!(parts[&Spot::Keyboard], Some(p.keyboard));
    assert_eq!(parts[&id("none")], None, "so it never counts as measured");
}

#[test]
fn the_button_for_light_or_dark_and_a_part_of_a_key_are_measured_by_what_they_lie_on() {
    let p = usual("board");
    let ids = ["bar.mode".to_string(), "bar.mode_on".into()];
    let either = Spot::Either(ids.to_vec());
    let named = ["lang", "bar.grip"].map(|k| Spot::Id(k.into()));
    let part = "{ share = { of = \"lang\", x = [0, 333], y = [0, 1000] } }";
    let part = format!("part = {part}").parse::<Table>().expect("TOML");
    let part: Spot = part["part"].clone().try_into().expect("a spot");
    let parts = p.parts([either.clone(), part].into_iter().chain(named.clone()), 4.0);
    assert_eq!(parts.len(), 3, "{parts:?}");
    let [lang, grip] = named.map(|k| parts[&k].expect("on the keyboard"));
    let mode = parts[&either].expect("in the bar");
    assert_eq!((mode.y, mode.w, mode.h), (grip.y, 48, 44));
    assert!(lang.y > grip.y && mode.x > lang.x);
}
