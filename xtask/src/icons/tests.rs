//! The shipped drawings and the files made from them.

mod folder;

use super::frame::Frame;
use super::*;

/// The drawings, by the place `icons.toml` names them at.
const DRAWINGS: [&str; 4] = ["app.full", "app.small", "app.gear", "app.gear_small"];
/// Shapes every SVG reader draws alike; no text, so no font changes a letter.
const SHAPES: [&str; 4] = ["svg", "path", "rect", "circle"];
/// What colours a letter on the X keycap, which Settings' gear moves aside.
const LETTER: &str = "#FFFFFF";
/// The pixels of each picture in an `.ico`: the taskbar's and the tray's at each display scale, then Explorer's.
const ICO: [u16; 14] = [16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 96, 128, 256];

/// The repo's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The project's icon settings.
fn settings() -> IconsConfig {
    let manifest: toml::Table = toml::from_str(include_str!("../../../Cargo.toml")).unwrap();
    let icons = &manifest["workspace"]["metadata"]["icons"];
    icons.clone().try_into().unwrap()
}

/// The made file `rel` as the repo holds it.
fn shipped(rel: &str) -> Vec<u8> {
    std::fs::read(repo().join("packaging").join(rel)).unwrap()
}

/// The pictures in the repo's `.ico` of the icon `name`.
fn ico(name: &str) -> Vec<Frame> {
    let bytes = shipped(&format!("windows/{name}.ico"));
    ico::read(&bytes, settings().windows.png_from).unwrap()
}

/// The SVG text of the drawing at `at`.
fn svg(at: &str) -> String {
    let themes = kx_theme::Themes::shipped().unwrap();
    let name = themes.icons.at(at).unwrap();
    let file = kx_theme::assets::icon_file(&repo().join("assets"), name).unwrap();
    std::fs::read_to_string(file).unwrap()
}

/// The drawing at `at`, at `px` pixels.
fn drawn(at: &str, px: u16) -> Frame {
    let drawing = draw::Drawing::parse(svg(at).into_bytes()).unwrap();
    drawing.at(px).unwrap()
}

/// The alpha of each pixel of row `y` in `frame`.
fn alphas(frame: &Frame, y: u16) -> Vec<u8> {
    let side = usize::from(frame.px);
    let row = frame.pixels().skip(usize::from(y) * side).take(side);
    row.map(|[.., alpha]| alpha).collect()
}

#[test]
fn the_made_files_equal_a_fresh_render() {
    let (root, config) = (repo(), settings());
    let files = made::all(&root, &config).unwrap();
    if let Err(err) = compare(&root, &config, &files) {
        panic!("{err}");
    }
}

#[test]
fn every_size_the_systems_ask_for_is_there() {
    let sizes = |frames: Vec<Frame>| frames.iter().map(|f| f.px).collect::<Vec<_>>();
    for name in ["keyxtend", "keyxtend-settings"] {
        assert_eq!(sizes(ico(name)), ICO, "{name}");
        for px in [16, 22, 24, 32, 48, 64, 128, 256, 512] {
            let png = shipped(&format!("linux/icons/hicolor/{px}x{px}/apps/{name}.png"));
            assert_eq!(Frame::from_png(&png).unwrap().px, px, "{name}");
        }
        let svg = shipped(&format!("linux/icons/hicolor/scalable/apps/{name}.svg"));
        assert!(draw::Drawing::parse(svg).is_ok(), "{name}");
    }
    let points = [16, 32, 128, 256, 512];
    let icns = icns::read(&points, &shipped("macos/keyxtend.icns")).unwrap();
    let iconset = [16, 32, 32, 64, 128, 256, 256, 512, 512, 1024];
    assert_eq!(sizes(icns), iconset, "Apple's iconset");
}

#[test]
fn pictures_of_few_pixels_come_from_the_small_drawing() {
    let config = settings();
    let small_below = kx_theme::Themes::shipped().unwrap().icons.app.small_below;
    for frame in ico("keyxtend-settings") {
        let at = if frame.px < small_below {
            "app.gear_small"
        } else {
            "app.gear"
        };
        let same = frame.near(&drawn(at, frame.px), config.tolerance);
        assert!(same, "{} pixels", frame.px);
    }
}

#[test]
fn a_drawing_holds_only_shapes_every_reader_draws_alike() {
    for at in DRAWINGS {
        let svg = svg(at);
        let opened = svg
            .split('<')
            .skip(1)
            .filter(|t| !t.starts_with(['/', '!']));
        for tag in opened {
            let name = tag.split([' ', '>']).next().unwrap();
            assert!(SHAPES.contains(&name), "{at} holds <{name}>");
        }
        for odd in ["style", "class", "url(", "transform", "currentColor"] {
            assert!(!svg.contains(odd), "{at} holds {odd}");
        }
    }
}

/// Settings' drawings show the app's own keycaps, so a change to one drawing reaches the other.
#[test]
fn settings_wears_the_same_keycaps_as_the_app() {
    for (app, gear) in [("app.full", "app.gear"), ("app.small", "app.gear_small")] {
        let gear = svg(gear);
        let held: Vec<&str> = gear.lines().collect();
        let app = svg(app);
        let caps = app.lines().skip(1).filter(|l| !l.contains(LETTER));
        for line in caps {
            assert!(held.contains(&line), "Settings lacks {line}");
        }
    }
}

#[test]
fn the_keycaps_edges_fall_on_whole_pixels() {
    for px in [16, 20, 22] {
        let frame = drawn("app.small", px);
        assert!(alphas(&frame, px / 2).iter().all(|a| *a == 255), "{px}");
    }
    for px in [24, 32, 40, 48, 64] {
        let frame = drawn("app.full", px);
        let eighth = usize::from(px / 8);
        let k = alphas(&frame, px / 4);
        let (cap, clear) = k.split_at(5 * eighth);
        assert!(cap.iter().all(|a| *a == 255), "K at {px}: {k:?}");
        assert!(clear.iter().all(|a| *a == 0), "K at {px}: {k:?}");
        let x = alphas(&frame, px - px / 4);
        let (clear, cap) = x.split_at(3 * eighth);
        assert!(clear.iter().all(|a| *a == 0), "X at {px}: {x:?}");
        assert!(cap.iter().all(|a| *a == 255), "X at {px}: {x:?}");
    }
}

/// Settings' X is small, and arms that merge make it a serif I.
#[test]
fn settings_x_keeps_its_arms_apart_at_few_pixels() {
    // Each drawing's width, then the middles of the X's left arm, gap and right arm, and of its first and last rows, all
    // in tenths of its units.
    let small = ("app.gear_small", 800, [175, 275, 375], [125, 375]);
    let full = ("app.gear", 640, [331, 387, 442], [307, 440]);
    let sizes = [
        (16, small),
        (20, small),
        (22, small),
        (24, full),
        (30, full),
        (32, full),
    ];
    for (px, (at, width, [left, gap, right], [first, last])) in sizes {
        let frame = drawn(at, px);
        let side = usize::from(px);
        // The X is white and its key blue, so red tells them apart.
        let red = |x: usize, y: usize| {
            let pixel = y * side / width * side + x * side / width;
            frame.pixels().nth(pixel).unwrap()[0]
        };
        let apart = red(gap, first) < 64 && red(gap, last) < 64;
        let white = red(left, first) > 192 && red(right, first) > 192;
        assert!(apart && white, "{px} pixels");
    }
}

#[test]
fn the_installer_s_pictures_are_made_files() {
    let manifest: toml::Table = toml::from_str(include_str!("../../../Cargo.toml")).unwrap();
    let icons = serde_json::to_value(&manifest["workspace"]["metadata"]["icons"]).unwrap();
    let json =
        serde_json::json!({"workspace_root": repo(), "metadata": {"icons": icons}}).to_string();
    let got = wizard::pictures(&json, "keyxtend", &[64, 128], 256)
        .unwrap()
        .unwrap();
    assert!(got.ico.is_file() && got.side.is_file(), "{got:?}");
    assert!(got.small.iter().all(|p| p.is_file()), "{got:?}");
    assert_eq!(
        wizard::pictures(&json, "keyxtend", &[65], 256).unwrap(),
        None
    );
    assert_eq!(wizard::pictures(&json, "other", &[64], 256).unwrap(), None);
    let side = std::fs::read(&got.side).unwrap();
    assert!(wizard::centred(&side, [404, 772]).is_some());
    assert!(wizard::centred(&side, [200, 772]).is_none(), "too narrow");
}
