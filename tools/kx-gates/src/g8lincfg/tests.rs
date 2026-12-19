use std::path::{Path, PathBuf};

use super::*;

const LINUX: &str = include_str!("../../kx-gates-linux.toml");
const LIMITS: &str = include_str!("../../kx-gates-p3.toml");
const SPEC: &str =
    include_str!("../../../../docs/superpowers/specs/2026-09-26-accessible-keyboard-design.md");

fn cfg() -> Cfg {
    parse(LINUX, LIMITS, PathBuf::from("gates")).unwrap()
}

#[test]
fn the_shipped_files_parse_with_limits_and_a_relative_program() {
    let c = cfg();
    assert!(c.g8.start_ms > 0.0 && c.g8.memory_mb > 0.0 && c.g8.idle_core_pct > 0.0);
    assert!(c.linux.quit_wait_ms > 0 && c.linux.ticks_per_s > 0);
    assert!(
        Path::new(&c.linux.program).is_relative(),
        "taken from the settings folder"
    );
    assert_eq!(c.program(), Path::new("gates").join(&c.linux.program));
}

#[test]
fn an_unknown_linux_key_is_refused() {
    let wrong = LINUX.replace("[g8linux]", "[g8linux]\nspare = 1");
    let e = parse(&wrong, LIMITS, PathBuf::new()).unwrap_err();
    assert!(e.contains(FILE), "{e}");
}

#[test]
fn the_log_is_in_the_data_folder_else_in_the_homes() {
    let c = cfg();
    let l = &c.linux;
    let tail = l.log.iter().collect::<PathBuf>();
    let data = |d: &'static str| {
        move |v: &str| {
            (v == l.data_env)
                .then(|| d.to_owned())
                .or_else(|| (v == l.home_env).then(|| "/h".to_owned()))
        }
    };
    assert_eq!(c.log(data("/d")), Some(Path::new("/d").join(&tail)));
    let home = l
        .home_data
        .iter()
        .fold(PathBuf::from("/h"), |p, d| p.join(d));
    assert_eq!(
        c.log(data("")),
        Some(home.join(&tail)),
        "an empty data folder counts as none"
    );
    assert_eq!(c.log(|_| None), None);
}

/// Version 1's limit in spec §10's row `metric`: the number after its first `≤ `.
fn spec_v1(metric: &str) -> f64 {
    let head = format!("| {metric} |");
    let row = SPEC.lines().find(|l| l.starts_with(&head));
    let row = row.unwrap_or_else(|| panic!("spec §10 has no {metric} row"));
    let after = row.split("≤ ").nth(1).expect("a limit");
    after.split_whitespace().next().unwrap().parse().unwrap()
}

#[test]
fn linuxs_own_start_and_memory_limits_are_spec_10s_and_win_over_g8s() {
    let c = cfg();
    let start = spec_v1("Cold start to visible keyboard, on Linux");
    let memory = spec_v1("Main process memory, idle, on Linux");
    assert_eq!((c.linux.start_ms, c.linux.memory_mb), (start, memory));
    assert_eq!(
        (c.g8.start_ms, c.g8.memory_mb),
        (start, memory),
        "in [g8]'s place"
    );
    let windows: LimitsFile = toml::from_str(LIMITS).unwrap();
    assert_eq!(
        (c.g8.commit_mb, c.g8.idle_core_pct),
        (windows.g8.commit_mb, windows.g8.idle_core_pct),
        "the rest stays [g8]'s"
    );
}
