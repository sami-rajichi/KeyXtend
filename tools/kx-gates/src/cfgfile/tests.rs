//! Tests of `cfgfile`.

use std::path::{Component, Path, PathBuf};

use super::*;
use crate::config;

/// The shipped settings file.
const SHIPPED: &str = include_str!("../../kx-gates.toml");
/// The shipped settings of the gates P3 adds.
const SHIPPED_P3: &str = include_str!("../../kx-gates-p3.toml");
/// The shipped settings P4 adds.
const SHIPPED_P4: &str = include_str!("../../kx-gates-p4.toml");
/// The shipped settings P5 adds.
const SHIPPED_P5: &str = include_str!("../../kx-gates-p5.toml");
/// The shipped settings P7 adds.
const SHIPPED_P7: &str = include_str!("../../kx-gates-p7.toml");
/// The shipped settings P8 adds.
const SHIPPED_P8: &str = include_str!("../../kx-gates-p8.toml");
/// The shipped settings P9 adds.
const SHIPPED_P9: &str = include_str!("../../kx-gates-p9.toml");
/// The shipped settings P10 adds.
const SHIPPED_P10: &str = include_str!("../../kx-gates-p10.toml");
/// The shipped settings P11 adds.
const SHIPPED_P11: &str = include_str!("../../kx-gates-p11.toml");
/// The shipped settings P12 adds.
const SHIPPED_P12: &str = include_str!("../../kx-gates-p12.toml");
/// The shipped settings P13 adds.
const SHIPPED_P13: &str = include_str!("../../kx-gates-p13.toml");
/// Every shipped settings file, by name.
const SHIPPED_ALL: [(&str, &str); 11] = [
    (FILE, SHIPPED),
    (P3_FILE, SHIPPED_P3),
    (P4_FILE, SHIPPED_P4),
    (P5_FILE, SHIPPED_P5),
    (P7_FILE, SHIPPED_P7),
    (P8_FILE, SHIPPED_P8),
    (P9_FILE, SHIPPED_P9),
    (P10_FILE, SHIPPED_P10),
    (P11_FILE, SHIPPED_P11),
    (P12_FILE, SHIPPED_P12),
    (P13_FILE, SHIPPED_P13),
];
/// The workspace manifest, whose `[workspace.metadata.tidy]` holds the file size rule.
const WORKSPACE: &str = include_str!("../../../../Cargo.toml");

#[test]
fn each_shipped_settings_file_stays_within_the_size_rule() {
    let ws: toml::Table = WORKSPACE.parse().expect("parses");
    let max = ws["workspace"]["metadata"]["tidy"]["max_file_lines"]
        .as_integer()
        .expect("a number");
    for (name, text) in SHIPPED_ALL {
        let lines = i64::try_from(text.lines().count()).expect("fits");
        assert!(
            lines <= max,
            "{name} has {lines} lines: move a section to its own file"
        );
    }
}

/// Cargo's build folder, in the repo root.
const BUILD_DIR: &str = "target";
/// The `[apps.*]` entry that is the test target window.
const TARGET_APP: &str = "target";

/// The settings file in the crate folder.
fn crate_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE)
}

/// `path` with `.` and `..` folded away by name, so a folder that does not exist yet still resolves.
fn fold(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The repo root: two folders above the crate folder.
fn repo_root() -> PathBuf {
    fold(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

/// Adds to `out` every string in `v` that starts at `.` or `..`.
fn dotted(v: &toml::Value, out: &mut Vec<String>) {
    match v {
        toml::Value::String(s) => {
            let first = Path::new(s).components().next();
            if matches!(first, Some(Component::CurDir | Component::ParentDir)) {
                out.push(s.clone());
            }
        }
        toml::Value::Array(items) => items.iter().for_each(|i| dotted(i, out)),
        toml::Value::Table(table) => table.values().for_each(|i| dotted(i, out)),
        _ => {}
    }
}

/// The CI workflow, whose G26 job prints the logs in the gates' out folder; a workspace path from this file.
const CI: &str = include_str!("../../../../.github/workflows/ci.yml");
/// The G26 job's variable that names that folder.
const GATE_LOGS: &str = "GATE_LOGS: ";

#[test]
fn the_g26_job_prints_the_logs_of_the_gates_out_folder() {
    let cfg = config::load().expect("kx-gates.toml loads");
    let named = CI.lines().find_map(|l| l.trim().strip_prefix(GATE_LOGS));
    let out = fold(&cfg.out_dir());
    assert_eq!(repo_root().join(named.expect("the G26 job names it")), out);
    let target = kx_target_window::config::load().expect("target config loads");
    let log_dir = fold(target.log.parent().expect("a folder"));
    assert_eq!(log_dir, out, "target-window's log is there too");
}

#[test]
fn the_crate_folder_is_used_when_no_file_sits_beside_the_exe() {
    assert_eq!(
        path(),
        Ok(crate_file()),
        "the test exe sits in target/<profile>/deps, without uiAccess"
    );
}

/// A folder for the exe and the crate folder, for `choose`.
const EXE_DIR: &str = "exe";
const CRATE_DIR: &str = "crate";

/// Where `choose` reads the settings for an exe folder, uiAccess or not, and the files beside the exe.
fn chosen(exe: bool, ui_access: bool, beside: &[&str]) -> Result<PathBuf, String> {
    let exe_dir = exe.then(|| Path::new(EXE_DIR));
    choose(exe_dir, Path::new(CRATE_DIR), Ok(ui_access), |n| {
        beside.contains(&n)
    })
}

#[test]
fn an_unknown_ui_access_reads_no_settings() {
    let why = "the token said nothing";
    let e = choose(
        Some(Path::new(EXE_DIR)),
        Path::new(CRATE_DIR),
        Err(why.into()),
        |_| true,
    )
    .expect_err("fails closed");
    assert!(e.contains(why) && e.contains("uiAccess"), "{e}");
}

#[test]
fn without_ui_access_the_crate_folder_serves_unless_the_file_sits_beside_the_exe() {
    assert_eq!(chosen(true, false, &[]), Ok(CRATE_DIR.into()));
    assert_eq!(chosen(false, false, &ALL), Ok(CRATE_DIR.into()));
    assert_eq!(chosen(true, false, &[FILE]), Ok(EXE_DIR.into()));
    assert_eq!(
        chosen(true, true, &ALL),
        Ok(EXE_DIR.into()),
        "uiAccess, all beside"
    );
}

#[test]
fn with_ui_access_any_file_missing_beside_the_exe_is_an_error_naming_it() {
    for gone in ALL {
        let rest: Vec<&str> = ALL.into_iter().filter(|n| *n != gone).collect();
        let e = chosen(true, true, &rest).expect_err(gone);
        assert!(e.contains(&format!("{gone} missing")), "{e}");
        assert!(
            ALL.iter().all(|n| e.contains(n)) && e.contains("dev-install"),
            "{e}"
        );
    }
    assert!(
        chosen(false, true, &ALL).is_err(),
        "no exe folder to read from"
    );
}

#[test]
fn the_ui_access_rule_covers_every_file_kx_gates_reads() {
    let all: std::collections::BTreeSet<_> = ALL.into_iter().collect();
    assert_eq!(all.len(), ALL.len(), "each file once");
    for name in OWN {
        assert!(all.contains(name), "{name}");
    }
    assert!(all.contains(spike_core::config::FILE) && all.contains(kx_target_window::config::FILE));
}

#[test]
fn folding_catches_a_path_that_leaves_the_repo() {
    let root = repo_root();
    assert!(fold(&root.join("target/gate-logs")).starts_with(&root));
    assert!(fold(&root.join("target/../docs")).starts_with(&root));
    assert!(!fold(&root.join("../elsewhere")).starts_with(&root));
    assert!(!fold(&root.join("target/../../elsewhere")).starts_with(&root));
}

#[test]
fn every_relative_path_stays_inside_the_repo() {
    let cfg = config::load().expect("kx-gates.toml loads");
    let mut paths = vec![cfg.out_dir(), cfg.dir.join(&cfg.g22_bench.worker)];
    paths.extend(cfg.apps.values().map(|app| cfg.program(&app.exe)));
    let mut strings = Vec::new();
    for (_, shipped) in SHIPPED_ALL {
        dotted(&toml::from_str(shipped).expect("parses"), &mut strings);
    }
    paths.extend(strings.iter().map(|s| cfg.dir.join(s)));
    let root = repo_root();
    for p in paths.iter().filter(|p| p.starts_with(&cfg.dir)) {
        assert!(
            fold(p).starts_with(&root),
            "{} leaves {}",
            p.display(),
            root.display()
        );
    }
    // Build output only: an un-rebased `../target` stays in the repo but not in its `target/`.
    let target = root.join(BUILD_DIR);
    let built = [
        ("paths.out", cfg.out_dir()),
        ("g22_bench.worker", cfg.dir.join(&cfg.g22_bench.worker)),
        (
            "g22_bench.weak_worker",
            cfg.dir.join(&cfg.g22_bench.weak_worker),
        ),
        ("apps.target.exe", cfg.program(&cfg.apps[TARGET_APP].exe)),
        ("gate_input.program", cfg.program(&cfg.gate_input.program)),
    ];
    for (key, p) in built {
        assert!(
            fold(&p).starts_with(&target),
            "{key} = {} is not under {}",
            p.display(),
            target.display()
        );
    }
}
