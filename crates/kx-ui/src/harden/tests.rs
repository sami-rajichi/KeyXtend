use super::*;
use proptest::prelude::*;

#[test]
fn qt_plugin_import_and_scene_graph_variables_are_qt_ones() {
    for name in [
        "QT_PLUGIN_PATH",
        "QT_QPA_PLATFORM_PLUGIN_PATH",
        "QML2_IMPORT_PATH",
        "QML_IMPORT_PATH",
        "QSG_RHI_BACKEND",
        "QV4_FORCE_INTERPRETER",
        "QT_SCALE_FACTOR",
    ] {
        assert!(is_qt(name.as_bytes()), "{name}");
    }
}

#[test]
fn every_drawing_variable_is_a_qt_one_so_the_clear_drops_an_outside_value_first() {
    for (name, value) in DRAW_VARS {
        assert!(is_qt(name.as_bytes()) && !value.is_empty(), "{name}");
    }
}

#[test]
fn distance_field_text_gets_grey_edges_as_curve_text_has() {
    // Qt's default draws subpixel colour fringes, which showed in our see-through windows.
    assert!(DRAW_VARS.contains(&("QSG_DISTANCEFIELD_ANTIALIASING", "gray")));
}

#[test]
fn the_garbage_collector_runs_each_cycle_whole() {
    // Qt 6.11.2's step-by-step cycles can free a new window's children while Qt makes it (ADR-0071).
    assert_eq!(GC_VARS, [("QV4_GC_TIMELIMIT", "0")]);
    for (name, _) in GC_VARS {
        assert!(
            is_qt(name.as_bytes()),
            "the clear drops an outside {name} first"
        );
    }
}

#[test]
fn the_qml_engine_takes_no_compiled_file_from_the_disk() {
    // Qt 6.11.2 splits the value at commas: `aot` is the build's own units, `qmlc` the files on the disk (ADR-0108).
    assert_eq!(CACHE_VARS, [("QML_DISK_CACHE", "aot")]);
    for name in [
        CACHE_VARS[0].0,
        "QML_FORCE_DISK_CACHE",
        "QML_DISK_CACHE_PATH",
    ] {
        assert!(is_qt(name.as_bytes()), "the clear drops an outside {name}");
    }
}

/// CI's Qt Quick action, which sets the garbage collection variable for each system's runs.
const QUICK_ACTION: &str = include_str!("../../../../.github/actions/quick/action.yml");
/// The Qt Quick tests' README, whose variable table sets it for local runs.
const QUICK_README: &str = include_str!("../../qmltest/README.md");

/// Every value `yaml` gives `name` on a `name: "value"` line.
fn yaml_values<'a>(yaml: &'a str, name: &str) -> Vec<&'a str> {
    yaml.lines()
        .filter_map(|l| l.trim().strip_prefix(name)?.strip_prefix(':'))
        .map(|v| v.trim().trim_matches('"'))
        .collect()
}

/// Every value a Markdown table row whose first cell is `name` in backticks gives it, in `md`.
fn row_values<'a>(md: &'a str, name: &str) -> Vec<&'a str> {
    let first = format!("`{name}`");
    md.lines()
        .filter_map(|l| {
            let mut cells = l.split('|').map(str::trim).skip(1);
            (cells.next()? == first).then(|| cells.next()).flatten()
        })
        .map(|v| v.trim_matches('`'))
        .collect()
}

#[test]
fn ci_and_the_quick_tests_readme_collect_garbage_as_the_app_does() {
    // Qt's test runner cannot read `GC_VARS`, so this holds both copies equal to it (ADR-0071).
    for (name, value) in GC_VARS {
        assert_eq!(
            yaml_values(QUICK_ACTION, name),
            [value],
            "the Quick action's {name}"
        );
        assert_eq!(
            row_values(QUICK_README, name),
            [value],
            "qmltest/README.md's {name}"
        );
    }
}

#[test]
fn a_copy_that_drifted_reads_as_it_stands() {
    let (name, _) = GC_VARS[0];
    assert_eq!(yaml_values(&format!("  {name}: \"5\"\n"), name), ["5"]);
    assert_eq!(
        row_values(&format!("| `{name}` | `5` | Why. |\n"), name),
        ["5"]
    );
}

/// No frame start waits, where Qt lets two frames queue and its wait stalls a window shown again.
const NO_WAIT: (&str, &str) = (LATENCY_VAR, "0");
/// What Qt 6.11.2 does alone, kept: the vblank thread runs and the update timer waits 5 ms.
const QT_OWN: [(&str, &str); 2] = [(NO_VBLANK_VAR, "0"), (IDLE_VAR, "5")];
/// The renderer keeps no spare buffers, where Qt keeps 2 MiB of each kind (ADR-0028).
const NO_POOL: (&str, &str) = (POOL_VAR, "0");

/// The `[ui]` defaults.
fn defaults() -> UiSettings {
    UiSettings::from_defaults().unwrap()
}

#[test]
fn the_default_timing_drops_the_frame_wait_keeps_qts_rest_and_waits_for_the_refresh() {
    let set = timing_vars(&defaults());
    let set: Vec<(&str, &str)> = set.iter().map(|(n, v)| (*n, v.as_str())).collect();
    assert_eq!(set, [&[NO_WAIT], QT_OWN.as_slice(), &[NO_POOL]].concat());
    assert_eq!(
        swap_interval(&defaults()),
        1,
        "each frame waits for the refresh (ADR-0026)"
    );
}

#[test]
fn every_timing_variable_is_a_qt_one_so_the_clear_drops_an_outside_value_first() {
    for (name, _) in timing_vars(&defaults()) {
        assert!(is_qt(name.as_bytes()), "{name}");
    }
}

#[test]
fn each_knob_sets_its_own_variable() {
    let s = UiSettings {
        frame_latency: 0,
        vblank_updates: false,
        update_idle_ms: 0,
        present_vsync: false,
        buffer_pool_bytes: 4096,
        ..defaults()
    };
    let set = timing_vars(&s);
    let set: Vec<(&str, &str)> = set.iter().map(|(n, v)| (*n, v.as_str())).collect();
    assert_eq!(
        set,
        [
            (LATENCY_VAR, "0"),
            (NO_VBLANK_VAR, "1"),
            (IDLE_VAR, "0"),
            (POOL_VAR, "4096")
        ]
    );
    assert_eq!(swap_interval(&s), 0, "no frame waits for the refresh");
}

#[test]
fn case_does_not_matter_as_windows_ignores_it() {
    for name in ["qt_plugin_path", "Qml2_Import_Path", "qsg_info"] {
        assert!(is_qt(name.as_bytes()), "{name}");
    }
}

#[test]
fn other_variables_stay() {
    for name in [
        "PATH",
        "QMAKE",
        "QTDIR",
        "Q",
        "",
        "XQT_PLUGIN_PATH",
        "KX_QT_X",
        "SystemRoot",
    ] {
        assert!(!is_qt(name.as_bytes()), "{name}");
    }
}

#[test]
fn a_name_with_any_tail_after_its_prefix_is_a_qt_one() {
    // A last letter the code page could not narrow, and a UTF-8 tail.
    for name in [
        &b"QT_PLUGIN_PAT\xC4"[..],
        "QML2_IMPORT_PATĤ".as_bytes(),
        b"QSG_\xFF",
    ] {
        assert!(is_qt(name), "{name:?}");
    }
}

#[test]
fn a_prefix_that_is_not_ascii_is_not_one() {
    for name in ["ＱＴ_PLUGIN_PATH", "QṪ_PLUGIN_PATH"] {
        assert!(!is_qt(name.as_bytes()), "{name}");
    }
}

#[test]
fn qt_names_keeps_only_qt_ones_in_order() {
    let list = b"PATH\0QT_PLUGIN_PATH\0HOME\0qml2_import_path\0\0=C:\0";
    let want: [&[u8]; 2] = [b"QT_PLUGIN_PATH", b"qml2_import_path"];
    assert_eq!(qt_names(list), want);
}

proptest! {
    #[test]
    fn a_prefix_in_either_case_with_any_tail_is_qt(
        prefix in proptest::sample::select(QT_PREFIXES.to_vec()),
        lower in any::<bool>(),
        tail in proptest::collection::vec(any::<u8>(), 0..8),
    ) {
        let head = if lower { prefix.to_ascii_lowercase() } else { prefix.to_owned() };
        prop_assert!(is_qt(&[head.as_bytes(), &tail].concat()));
    }

    #[test]
    fn a_name_is_qt_exactly_when_a_prefix_starts_it(name in proptest::collection::vec(any::<u8>(), 0..12)) {
        let starts = |p: &&str| name.len() >= p.len() && name[..p.len()].eq_ignore_ascii_case(p.as_bytes());
        prop_assert_eq!(is_qt(&name), QT_PREFIXES.iter().any(starts));
    }

    #[test]
    fn qt_names_never_holds_an_end_or_a_name_that_is_not_qt(
        list in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        for name in qt_names(&list) {
            prop_assert!(is_qt(name) && !name.contains(&NAME_END));
        }
    }
}
