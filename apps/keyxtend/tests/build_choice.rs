//! The build script's choice: every release build pins the folders it loads from, but the gate-only ones, which find Qt
//! through `PATH` and never ship; every release build opens no console, and a Linux release program gets the RUNPATH
//! the stage's Linux layout needs.

#[path = "../build/choice.rs"]
mod choice;

/// The app's manifest, whose features name the gate-only builds.
const MANIFEST: &str = include_str!("../Cargo.toml");
/// The gate-only features, as the manifest names them.
const GATES: [&str; 2] = ["gate-input", "gate-voice"];
/// The prefix of the variable Cargo sets for a build script per turned-on feature.
const FEATURE_VAR: &str = "CARGO_FEATURE_";
/// A profile that is not the release one.
const DEBUG: &str = "debug";

#[test]
fn every_release_build_pins_its_folders_but_the_gate_ones() {
    let release = choice::RELEASE;
    assert!(choice::pins(release, false));
    assert!(!choice::pins(release, true), "a gate build uses `PATH`");
    assert!(!choice::pins(DEBUG, false), "so does a debug build");
    assert!(!choice::pins(DEBUG, true));
}

#[test]
fn every_release_build_opens_no_console() {
    assert!(choice::no_console(choice::RELEASE));
    assert!(!choice::no_console(DEBUG));
}

#[test]
fn the_variables_read_are_cargos_for_the_apps_gate_features() {
    let manifest: toml::Table = MANIFEST.parse().expect("the manifest parses");
    let features = manifest["features"].as_table().expect("a features table");
    let vars: Vec<String> = GATES
        .iter()
        .map(|g| format!("{FEATURE_VAR}{}", g.to_uppercase().replace('-', "_")))
        .collect();
    for gate in GATES {
        assert!(features.contains_key(gate), "{gate}");
    }
    assert_eq!(choice::GATE_VARS.to_vec(), vars);
}

/// The root manifest, which lays out the stage.
const ROOT_MANIFEST: &str = include_str!("../../../Cargo.toml");
/// A system that links no RUNPATH.
const WINDOWS: &str = "windows";

#[test]
fn a_linux_release_program_finds_qt_by_the_stages_layout() {
    assert!(choice::links_runpath(choice::RELEASE, choice::LINUX));
    assert!(!choice::links_runpath(DEBUG, choice::LINUX));
    assert!(!choice::links_runpath(choice::RELEASE, WINDOWS));
    let path = choice::runpath(ROOT_MANIFEST);
    assert_eq!(path.as_deref(), Ok("$ORIGIN/../lib"));
    assert!(
        choice::runpath("").is_err(),
        "a manifest without the layout fails the build"
    );
}
