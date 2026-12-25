//! Tests of what only the gate build of `gate-input` takes, and that the picture tool's table names it so.

use super::*;

#[test]
fn the_gate_build_takes_the_gate_flag_alone_or_before_show() {
    let sim = Ok((Command::Show, Input::Sim));
    assert_eq!(parse(args(&[SIM_INPUT])), sim);
    assert_eq!(parse(args(&[SIM_INPUT, "--show"])), sim);
    assert_eq!(parse(args(&["--show"])), Ok(hand(Command::Show)));
    assert_eq!(parse(args(&["--quit"])), Ok(hand(Command::Quit)));
}

#[test]
fn the_gate_build_still_refuses_anything_else() {
    for many in [
        &[SIM_INPUT, "--quit"][..],
        &["--show", SIM_INPUT],
        &[SIM_INPUT, SIM_INPUT],
        &[SIM_INPUT, "--show", "--show"],
        &[SIM_INPUT, "-platform"],
    ] {
        assert_eq!(parse(args(many)), Err(ArgError::Many), "{many:?}");
    }
    for bad in ["--sim-input=1", "--Sim-Input", "-sim-input", "--sim-input "] {
        let refused = Err(ArgError::Unknown(bad.to_owned()));
        assert_eq!(parse(args(&[bad])), refused, "{bad:?}");
    }
}

#[test]
fn the_gate_build_takes_a_scale_after_its_flag_only() {
    let line = |percent| args(&[SIM_INPUT, SCALE_FLAG, percent]);
    for (text, percent) in [("100", 100), ("160", 160), ("400", 400)] {
        let (command, flags) = read(line(text)).expect("a scale reads");
        assert_eq!((command, flags.input), (Command::Show, Input::Sim));
        let scale = flags.filmed.map(|f| f.percent);
        assert_eq!((scale, flags.named), (Some(percent), false));
    }
    let (_, plain) = read(args(&[SIM_INPUT])).expect("reads");
    assert_eq!(plain.filmed, None);
    for bad in ["99", "401", "1.6", "160%", "-160", "", "x"] {
        assert_eq!(read(line(bad)).err(), Some(ArgError::Many), "{bad:?}");
    }
    for bad in [&[SCALE_FLAG, "160"][..], &[SCALE_FLAG, "160", SIM_INPUT]] {
        assert_eq!(read(args(bad)).err(), Some(ArgError::Many), "{bad:?}");
    }
}

#[test]
fn the_gate_build_leaves_the_clipboard_watch_off_only_after_a_scale() {
    let deaf = |line: &[&str]| read(args(line)).map(|(_, f)| f.filmed.map(|f| (f.percent, f.deaf)));
    let whole = [SIM_INPUT, SCALE_FLAG, "160", DEAF_FLAG];
    assert_eq!(deaf(&whole), Ok(Some((160, true))));
    assert_eq!(deaf(&whole[..3]), Ok(Some((160, false))));
    assert_eq!(deaf(&[SIM_INPUT]), Ok(None));
    for bad in [
        &[SIM_INPUT, DEAF_FLAG][..],
        &[SIM_INPUT, SCALE_FLAG, DEAF_FLAG, "160"],
        &[SIM_INPUT, SCALE_FLAG, "160", DEAF_FLAG, DEAF_FLAG],
        &[SIM_INPUT, SCALE_FLAG, "160", "--quit"],
        &[SIM_INPUT, SCALE_FLAG, "99", DEAF_FLAG],
    ] {
        assert_eq!(deaf(bad), Err(ArgError::Many), "{bad:?}");
    }
}

#[test]
fn the_gate_build_gives_settings_a_width_only_after_the_clipboard_watch_is_off() {
    let wide =
        |line: &[&str]| read(args(line)).map(|(_, f)| f.filmed.map(|f| (f.deaf, f.settings)));
    let whole = [SIM_INPUT, SCALE_FLAG, "110", DEAF_FLAG, WIDTH_FLAG, "680"];
    assert_eq!(wide(&whole), Ok(Some((true, Some(680)))));
    assert_eq!(wide(&whole[..4]), Ok(Some((true, None))));
    for bad in [
        &whole[..5],
        &[SIM_INPUT, WIDTH_FLAG, "680"],
        &[SIM_INPUT, SCALE_FLAG, "110", WIDTH_FLAG, "680"],
        &[SIM_INPUT, SCALE_FLAG, "110", WIDTH_FLAG, "680", DEAF_FLAG],
        &[WIDTH_FLAG],
    ] {
        assert!(wide(bad).is_err(), "{bad:?}");
    }
    for bad in ["680.5", "680px", "-680", "", "x"] {
        let line = [SIM_INPUT, SCALE_FLAG, "110", DEAF_FLAG, WIDTH_FLAG, bad];
        assert_eq!(wide(&line), Err(ArgError::Many), "{bad:?}");
    }
}

#[test]
fn the_gate_build_hears_the_systems_mode_as_told_only_between_those_two() {
    let told = |rest: &str| {
        let line = format!("{SIM_INPUT} {SCALE_FLAG} 110 {rest}");
        let words: Vec<&str> = line.split(' ').collect();
        read(args(&words)).map(|(_, f)| f.filmed.map(|f| (f.system, f.settings)))
    };
    let (dark, wide) = (format!("{SYSTEM_FLAG} dark"), format!("{WIDTH_FLAG} 680"));
    let whole = told(&format!("{DEAF_FLAG} {dark} {wide}"));
    assert_eq!(whole, Ok(Some((Some(true), Some(680)))));
    assert_eq!(
        told(&format!("{DEAF_FLAG} {dark}")),
        Ok(Some((Some(true), None)))
    );
    let light = told(&format!("{DEAF_FLAG} {SYSTEM_FLAG} light"));
    assert_eq!(light, Ok(Some((Some(false), None))));
    for bad in [
        dark.clone(),
        format!("{DEAF_FLAG} {SYSTEM_FLAG}"),
        format!("{DEAF_FLAG} {SYSTEM_FLAG} auto"),
        format!("{DEAF_FLAG} {dark} {WIDTH_FLAG}"),
        format!("{DEAF_FLAG} {wide} {dark}"),
    ] {
        assert_eq!(told(&bad), Err(ArgError::Many), "{bad:?}");
    }
}

#[test]
fn the_gate_build_takes_a_file_of_poses_by_its_whole_path_only_before_the_width() {
    let file = std::env::temp_dir().join("pose.toml");
    let whole = file.to_str().expect("UTF-8");
    let posed = |rest: &[&str]| {
        let line = [&[SIM_INPUT, SCALE_FLAG, "110"][..], rest].concat();
        read(args(&line)).map(|(_, f)| f.filmed.map(|f| (f.posed, f.settings)))
    };
    let line = [DEAF_FLAG, POSED_FLAG, whole, WIDTH_FLAG, "680"];
    assert_eq!(posed(&line), Ok(Some((Some(file.clone()), Some(680)))));
    let line = [DEAF_FLAG, SYSTEM_FLAG, "dark", POSED_FLAG, whole];
    assert_eq!(posed(&line), Ok(Some((Some(file.clone()), None))));
    for bad in [
        &[POSED_FLAG, whole][..],
        &[DEAF_FLAG, POSED_FLAG],
        &[DEAF_FLAG, POSED_FLAG, "pose.toml"],
        &[DEAF_FLAG, POSED_FLAG, whole, SYSTEM_FLAG, "dark"],
        &[DEAF_FLAG, WIDTH_FLAG, "680", POSED_FLAG, whole],
    ] {
        assert_eq!(posed(bad), Err(ArgError::Many), "{bad:?}");
    }
}

/// The settings of the tool that films this build.
const FILMS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/kx-gates/kx-gates-shots.toml"
);

#[test]
fn the_picture_tool_names_these_flags_scales_and_the_line_it_waits_for() {
    let table: toml::Table = std::fs::read_to_string(FILMS).unwrap().parse().unwrap();
    let app = &table["shots"]["app"];
    let text = |key: &str| app[key].as_str().unwrap().to_owned();
    assert_eq!(
        [text("scale_flag"), text("deaf_flag"), text("system_flag")],
        [SCALE_FLAG, DEAF_FLAG, SYSTEM_FLAG].map(String::from)
    );
    let looks = table["shots"]["look"].as_array().unwrap();
    let mode = |l: &toml::Value| l["mode"].as_str().unwrap().to_owned();
    assert!(
        looks
            .iter()
            .map(mode)
            .all(|m| SYSTEMS.iter().any(|(name, _)| *name == m))
    );
    assert_eq!(text("deaf_line"), crate::deaf::LINE);
    assert_eq!(text("posed_flag"), POSED_FLAG);
    assert_eq!(text("posed_line"), crate::posed::pose::LINE);
    assert_eq!(
        table["shots"]["window"]["width_flag"].as_str(),
        Some(WIDTH_FLAG)
    );
    let ends: Vec<_> = app["scales"]
        .as_array()
        .unwrap()
        .iter()
        .map(toml::Value::as_integer)
        .collect();
    assert_eq!(
        ends,
        [SCALES.start(), SCALES.end()].map(|s| Some(i64::from(*s)))
    );
}

#[test]
fn the_sign_in_flag_never_goes_beside_the_gate_flag() {
    for bad in [[SIM_INPUT, SIGN_IN_FLAG], [SIGN_IN_FLAG, SIM_INPUT]] {
        assert_eq!(read(args(&bad)).err(), Some(ArgError::Many), "{bad:?}");
    }
}
