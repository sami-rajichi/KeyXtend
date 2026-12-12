//! Tests of `cli`.

mod trial;

use super::*;

fn args(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

#[test]
fn parses_each_gate() {
    let a = parse(&args("g1 notepad --count 5 --seed 7")).expect("parses");
    assert_eq!(
        a,
        Args {
            gate: "g1".into(),
            name: "notepad".into(),
            count: Some(5),
            seed: Some(7),
            attach: false,
            pause_ms: None,
            device: None,
            model: None,
        }
    );
    let a = parse(&args("g1 word --attach --pause 100")).expect("parses");
    assert!(a.attach);
    assert_eq!(a.pause_ms, Some(100));
    assert_eq!(
        parse(&args("g2 keyxtend --clicks 10"))
            .expect("parses")
            .count,
        Some(10)
    );
    assert_eq!(parse(&args("g3 keyxtend")).expect("parses").count, None);
    assert_eq!(parse(&args("g5 plain")).expect("parses").name, "plain");
    assert_eq!(parse(&args("g5 admin")).expect("parses").name, "admin");
    let a = parse(&args("assist right --secs 30")).expect("parses");
    assert_eq!((a.name.as_str(), a.count), ("right", Some(30)));
    let a = parse(&args("g4 keyxtend --clicks 50 --seed 3")).expect("parses");
    assert_eq!(
        (a.gate.as_str(), a.count, a.seed),
        ("g4", Some(50), Some(3))
    );
}

#[test]
fn only_g22_on_the_product_or_its_bench_takes_a_device_pick_and_a_bad_one_is_refused() {
    let card = parse(&args("g22 keyxtend --device Vulkan1")).expect("parses");
    assert_eq!(card.device, DevicePick::parse("Vulkan1"));
    assert_eq!(parse(&args("g22 keyxtend")).expect("parses").device, None);
    let bad = parse(&args("g22 keyxtend --device Vulkan/1")).expect_err("no pick");
    assert!(
        bad.contains(g22::DEVICE_FLAG) && !bad.contains('\n'),
        "{bad}"
    );
    for other in ["g22 staged --device cpu", "g19 keyxtend --device cpu"] {
        let e = parse(&args(other)).expect_err(other);
        assert!(e.starts_with("unknown option"), "{other}: {e}");
    }
}

#[test]
fn a_click_run_counts_its_option_or_setting_and_refuses_one_past_the_guards_limit() {
    let cfg = config::load().expect("loads");
    let count = |s: &str| clicks(&cfg, &parse(&args(s)).expect("parses"));
    assert_eq!(count("g2 keyxtend --clicks 5"), Ok(5));
    assert_eq!(count("g2 keyxtend"), Ok(cfg.g2.clicks));
    assert_eq!(count("g4 keyxtend"), Ok(cfg.g4.clicks));
    let e = count("g4 keyxtend --clicks 100000").expect_err("past the limit");
    assert!(e.contains("g4") && e.contains("limit"), "{e}");
}

/// Command lines of gates that take only a name, each of which `parse` must take.
const NAME_ONLY: &[&str] = &[
    "g6 chrome",
    "g6 hang",
    "g6 unaware",
    "g7 keyxtend",
    "g12 keyxtend",
    "g17 explorer",
    "g18 notepad",
    "g19 core",
    "g19 keyxtend",
    "g19 translate-read",
    "g19 translate-beside",
    "g19 look",
    "g20 notepad",
    "g21 win32",
    "g22 keyxtend",
    "g22 bench",
    "g22 staged",
    "g23 keyxtend",
    "g24 keyxtend",
    "g24 trap",
    "g25 notepad",
    "close qt",
    "close keyxtend",
    "g8 keyxtend",
    "g8 weak",
    "g8 arabic",
    "g8 hook",
    "g8 hook-weak",
    "g9 keyxtend",
    "g10 keyxtend",
    "g11 keyxtend",
    "g13 keyxtend",
    "g26 keyxtend",
    "g21 keyxtend",
    "g27 keyxtend",
    "g8 predict",
    "g8 clip",
    "g20 keyxtend",
    "g20 worker",
];

#[test]
fn parses_gates_that_take_only_a_name() {
    for probe in NAME_ONLY {
        let a = parse(&args(probe)).expect("parses");
        assert_eq!((a.count, a.seed), (None, None));
        assert!(named(&a.gate).is_some(), "{probe} has no run");
    }
}

#[test]
fn a_keyboard_gate_refuses_a_face_that_is_gone() {
    let e = parse(&args("g2 slint")).expect_err("slint is gone");
    assert!(e.contains("unknown keyboard"), "{e}");
}

/// Command lines `parse` must refuse: missing parts, options a gate does not take, and faces that are gone.
const BAD_INPUT: &[&str] = &[
    "",
    "g1",
    "g9 x",
    "g1 target --clicks 3",
    "g3 keyxtend --seed 1",
    "g2 keyxtend --clicks",
    "g1 target --count x",
    "g2 keyxtend --attach",
    "g2 keyxtend --pause 5",
    "g1 word --pause",
    "g4 keyxtend --attach",
    "g4 keyxtend --count 5",
    "g4 keyxtend --pause 5",
    "g5 plain --seed 1",
    "assist grab --seed 1",
    "g17 notepad --seed 1",
    "g18 chrome --clicks 5",
    "g6 word --count 2",
    "g19 core --seed 1",
    "g19 qt",
    "g20 notepad --count 3",
    "g21 chrome --clicks 2",
    "g22",
    "g22 bench --seed 1",
    "g22 staged --pause 10",
    "g22 qt",
    "g22 typing",
    "g25 notepad --attach",
    "g23 keyxtend --seed 2",
    "g23 qt",
    "g24 qt",
    "g7 keyxtend --seed 1",
    "g12 keyxtend --seed 1",
    "g12 keyxtend --clicks 5",
    "g12 qt",
    "g2 qt",
    "g3 qt",
    "g4 qt --clicks 5",
    "g7 qt",
    "g24 keyxtend --clicks 3",
    "g24 trap --seed 1",
    "g23 trap",
];

#[test]
fn rejects_bad_input() {
    for bad in BAD_INPUT {
        assert!(parse(&args(bad)).is_err(), "{bad} should fail");
    }
}

#[test]
fn named_gates_take_no_option_and_only_their_names() {
    for bad in [
        "g8 qt",
        "g8 keyxtend --clicks 5",
        "g26 keyxtend --clicks 5",
        "g11 keyxtend --seed 1",
        "g27 qt",
        "g27 keyxtend --seed 1",
        "g8 predict --clicks 5",
        "g28 keyxtend",
        "g14 keyxtend",
    ] {
        assert!(parse(&args(bad)).is_err(), "{bad} should fail");
    }
}

#[test]
fn the_help_names_every_gate_that_takes_only_a_name() {
    let help = crate::usage::usage();
    for (gate, ..) in GATES.iter().filter(|g| g.2.is_some()) {
        assert!(help.contains(&format!("kx-gates {gate} <")), "{gate}");
    }
}

#[test]
fn every_gate_holds_the_mouse_but_the_ones_that_need_the_owners_own_mouse() {
    for gate in [
        "g1", "g2", "g3", "g4", "g8", "g9", "g21", "g23", "g25", "g27",
    ] {
        assert_eq!(mouse(gate, "x"), Mouse::Held, "{gate}");
    }
    for gate in ["g5", "g6", "g12", "g17", "g18"] {
        assert_eq!(
            mouse(gate, "x"),
            Mouse::Drives,
            "{gate} drives the test build"
        );
    }
    for gate in ["assist", "g13", "g26", "close", "g99"] {
        assert_eq!(mouse(gate, "x"), Mouse::Free, "{gate}");
    }
    let names: std::collections::BTreeSet<_> = GATES.iter().map(|g| g.0).collect();
    assert_eq!(names.len(), GATES.len(), "each gate once");
}

#[test]
fn g8s_hook_names_drive_the_test_build_and_its_other_names_stay_held() {
    for name in [g8hook::HOOK, g8hook::HOOK_WEAK] {
        assert_eq!(mouse("g8", name), Mouse::Drives, "g8 {name}");
        assert_eq!(mouse("g9", name), Mouse::Held, "only G8's");
    }
    assert_eq!(mouse("g8", crate::product::NAME), Mouse::Held);
    assert_eq!(mouse("g8", crate::g8::WEAK), Mouse::Held);
    assert_eq!(mouse("g8", crate::g8lang::ARABIC), Mouse::Held);
    assert_eq!(mouse("g8", crate::g8lang::LANG), Mouse::Held);
    assert_eq!(mouse("g8", crate::g8predict::PREDICT), Mouse::Held);
}

#[test]
fn g19_drives_the_test_build_and_leaves_the_mouse_to_the_owner_for_the_translate_page() {
    assert_eq!(mouse("g19", crate::product::NAME), Mouse::Drives);
    assert_eq!(mouse("g19", crate::g19chips::TERMINALS), Mouse::Drives);
    assert_eq!(mouse("g19", crate::g19chips::HUNG), Mouse::Drives);
    assert_eq!(
        mouse("g19", crate::g19chips::READ),
        Mouse::Free,
        "the owner clicks Yes"
    );
    assert_eq!(
        mouse("g19", crate::g19chips::BESIDE),
        Mouse::Free,
        "beside the owner's own keyboard"
    );
    assert_eq!(
        mouse("g19", crate::g19chips::LOOK),
        Mouse::Free,
        "it moves nothing"
    );
    assert_eq!(mouse("g19", crate::g19::CORE), Mouse::Held);
    assert_eq!(
        mouse("g23", crate::g19chips::READ),
        Mouse::Held,
        "only G19's"
    );
}

#[test]
fn g24s_trap_part_holds_the_mouse_as_its_full_run_does() {
    assert_eq!(mouse("g24", crate::g24::TRAP), Mouse::Held);
    assert_eq!(mouse("g24", crate::product::NAME), Mouse::Held);
}

#[test]
fn g22s_bench_and_staged_edges_move_nothing_and_its_product_run_holds_the_mouse() {
    assert_eq!(mouse("g22", crate::g22::BENCH), Mouse::Free);
    assert_eq!(mouse("g22", crate::g22::STAGED), Mouse::Free);
    assert_eq!(mouse("g22", crate::product::NAME), Mouse::Held);
}
