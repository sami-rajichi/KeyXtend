//! What a stage holds, over this workspace's own table, a made-up Qt and made-up trees.

use super::super::gather::{Source, Tree};
use super::super::held::{Held, Versions, held};
use super::super::table::Table;
use super::gather::{root, tools};

/// `cargo metadata` of one crate of ours and two by others.
fn metadata() -> String {
    let package = |name: &str, licence: &str, source: Option<&str>| {
        serde_json::json!({
            "name": name, "version": "1.0.0", "license": licence, "source": source,
            "manifest_path": format!("/reg/{name}/Cargo.toml"),
        })
    };
    let reg = Some("registry+https://x");
    let packages = [
        package("keyxtend", "MIT", None),
        package("a", "MIT", reg),
        package("b", "MIT/Apache-2.0", reg),
    ];
    serde_json::json!({ "packages": packages }).to_string()
}

/// What the stage holds on `system`.
fn on(system: &str) -> Held {
    let dir = tools("held");
    let (qt, metadata) = (dir.path().join("qt"), metadata());
    let tree = |package: &str, text: &str| Tree {
        package: package.to_owned(),
        text: text.to_owned(),
    };
    let source = Source {
        system,
        root: root(),
        rust: dir.path().join("rust"),
        qt: (&qt, "9.8.7"),
        qt_files: vec!["bin/Qt6Core.dll".to_string()],
        metadata: &metadata,
        trees: vec![
            tree("keyxtend", "keyxtend v1.0.0 (/ws)\na v1.0.0\nb v1.0.0\n"),
            tree("keyxtend-worker", "a v1.0.0\n"),
        ],
    };
    let versions = Versions {
        rust: "1.99.0".into(),
        libs: vec![("msvcp140.dll".into(), "14.44.1".into())],
    };
    held(&Table::load().unwrap(), &source, &versions).unwrap()
}

#[test]
fn each_program_holds_its_own_crates() {
    let held = on("windows");
    let names = |n: usize| {
        let (package, crates) = &held.programs[n];
        let crates = crates.iter().map(|c| c.name.as_str());
        (package.as_str(), crates.collect::<Vec<_>>())
    };
    assert_eq!(names(0), ("keyxtend", vec!["a", "b"]));
    assert_eq!(names(1), ("keyxtend-worker", vec!["a"]));
}

#[test]
fn every_other_part_of_the_table_is_told_with_the_version_a_tool_knows() {
    let table = Table::load().unwrap();
    for system in ["windows", "linux"] {
        let held = on(system);
        let version = |start: &str| {
            let part = held.parts.iter().find(|p| p.name.starts_with(start));
            part.map(|p| p.version.clone())
        };
        assert_eq!(version("Qt"), Some(Some("9.8.7".into())));
        let std = version("The Rust standard library");
        assert_eq!(std, Some(Some("1.99.0".into())));
        let runtime = (system == "windows").then(|| Some("14.44.1".into()));
        assert_eq!(version("Microsoft Visual C++"), runtime);
        assert_eq!(version("Rubik"), Some(None));
        assert_eq!(version("Rust crates"), None, "each crate stands for itself");
        assert_eq!(held.parts.len() + 1, table.parts_on(system).count());
        let words = held
            .parts
            .iter()
            .map(|p| format!("{} {}", p.name, p.source));
        let words: Vec<String> = words.collect();
        assert!(words.iter().all(|w| !w.contains('{')), "{words:?}");
    }
}

#[test]
fn what_runs_nothing_is_told_apart_from_the_libraries() {
    let held = on("linux");
    let data: Vec<&str> = held
        .parts
        .iter()
        .filter(|p| p.data)
        .map(|p| p.name.as_str())
        .collect();
    for name in ["Rubik", "Lucide icons", "IBM Plex Sans"] {
        assert!(data.contains(&name), "{name}");
    }
    for start in ["Silero VAD", "Word packs", "Sounds by"] {
        assert!(data.iter().any(|n| n.starts_with(start)), "{start}");
    }
    for start in [
        "Qt",
        "The Rust",
        "transcribe.cpp",
        "ICU",
        "X11's",
        "The core protocol",
    ] {
        assert!(!data.iter().any(|n| n.starts_with(start)), "{start}");
    }
}
