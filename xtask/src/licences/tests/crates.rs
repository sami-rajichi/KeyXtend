//! The crates a program holds and their texts, over made-up packages.

use std::path::{Path, PathBuf};

use super::super::LicenceError;
use super::super::crates::{Crate, shipped, texts, write};
use super::super::table::{CrateRules, Table};
use crate::devtools::paths;
use crate::test_support::TempDir;

/// The project's own rules.
fn rules() -> CrateRules {
    Table::load().unwrap().crates
}

/// `cargo metadata` of a workspace crate, two versions of a crate by others, and one that never ships.
fn metadata() -> String {
    let package = |name: &str, version: &str, source: Option<&str>| {
        serde_json::json!({
            "name": name, "version": version, "license": "MIT", "source": source,
            "manifest_path": format!("/reg/{name}-{version}/Cargo.toml"),
        })
    };
    let reg = Some("registry+https://x");
    let packages = [
        package("ours", "0.1.0", None),
        package("a", "1.0.0", reg),
        package("a", "2.0.0", reg),
        package("build-only", "1.0.0", reg),
    ];
    serde_json::json!({ "packages": packages }).to_string()
}

#[test]
fn the_crates_in_the_trees_are_named_once_without_our_own() {
    let trees = [
        "ours v0.1.0 (/ws/ours)\na v1.0.0\na v1.0.0 (*)\n",
        "a v2.0.0\n\na v1.0.0\n",
    ];
    let found = shipped(&metadata(), trees).unwrap();
    let names: Vec<_> = found
        .iter()
        .map(|c| (c.name.as_str(), c.version.as_str()))
        .collect();
    assert_eq!(names, [("a", "1.0.0"), ("a", "2.0.0")]);
    assert_eq!(found[0].dir, PathBuf::from("/reg/a-1.0.0"));
}

#[test]
fn a_crate_cargo_does_not_know_is_refused() {
    let found = shipped(&metadata(), ["gone v1.0.0\n"]);
    assert!(
        matches!(found, Err(LicenceError::NoText { .. })),
        "{found:?}"
    );
}

/// A crate offering `licence`, whose package holds `files`.
fn package(label: &str, licence: &str, files: &[(&str, &str)]) -> (TempDir, Crate) {
    let dir = TempDir::new(label);
    for (name, text) in files {
        let path = paths::join_rel(dir.path().join("pkg"), name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::create_dir_all(dir.path().join("pkg")).unwrap();
    let krate = Crate {
        name: "x".to_string(),
        version: "1.0.0".to_string(),
        licence: licence.to_string(),
        dir: dir.path().join("pkg"),
    };
    (dir, krate)
}

#[test]
fn a_packages_own_files_are_its_texts() {
    let files = [
        ("LICENSE-MIT", "mit"),
        ("license-apache", "apache"),
        ("COPYING", "copying"),
        ("LICENSES/ISC.txt", "isc"),
        ("LICENSE-GPLv2", "gpl"),
        ("src/license.rs", "code"),
        ("README.md", "readme"),
    ];
    let (dir, krate) = package("crate-own", "MIT OR Apache-2.0", &files);
    let mut found = texts(&krate, &rules(), dir.path(), "std").unwrap();
    found.sort();
    assert_eq!(found, ["apache", "copying", "isc", "mit"]);
}

#[test]
fn a_crate_without_a_file_gets_the_text_that_names_no_author() {
    for licence in [
        "MIT OR Apache-2.0",
        "MIT/Apache-2.0",
        "0BSD OR MIT OR Apache-2.0",
    ] {
        let (dir, krate) = package("crate-std", licence, &[("README.md", "readme")]);
        let found = texts(&krate, &rules(), dir.path(), "std");
        assert_eq!(found, Ok(vec!["std".to_string()]), "{licence}");
    }
}

#[test]
fn a_crate_without_a_file_gets_our_copy_where_the_table_names_one() {
    let (dir, krate) = package("crate-ours", "MIT", &[]);
    let mut rules = rules();
    rules
        .ours
        .insert("x".to_string(), "kept/LICENSE".to_string());
    std::fs::create_dir(dir.path().join("kept")).unwrap();
    let missing = texts(&krate, &rules, dir.path(), "std").unwrap_err();
    assert!(missing.to_string().contains("kept/LICENSE"), "{missing}");
    std::fs::write(dir.path().join("kept").join("LICENSE"), "ours").unwrap();
    let found = texts(&krate, &rules, dir.path(), "std");
    assert_eq!(found, Ok(vec!["ours".to_string()]));
}

#[test]
fn a_crate_without_any_text_is_refused_by_name() {
    let blank = &[("LICENSE", " \n")][..];
    for (label, licence, files) in [
        ("crate-none", "MIT", &[][..]),
        ("crate-blank", "MIT", blank),
        ("crate-both", "(MIT OR Apache-2.0) AND Unicode-3.0", &[][..]),
        ("crate-gpl", "MIT", &[("COPYING-GPL", "gpl")][..]),
    ] {
        let (dir, krate) = package(label, licence, files);
        let refused = texts(&krate, &rules(), dir.path(), "std").unwrap_err();
        assert!(refused.to_string().contains("x 1.0.0"), "{refused}");
    }
}

#[test]
fn the_file_lists_each_crate_with_the_numbers_of_its_texts() {
    let krate = |name: &str| Crate {
        name: name.to_string(),
        version: "1.0.0".to_string(),
        licence: "MIT".to_string(),
        dir: Path::new("").to_path_buf(),
    };
    let held = |texts: &[&str]| texts.iter().map(ToString::to_string).collect::<Vec<_>>();
    let crates = [
        (krate("a"), held(&["one", "two"])),
        (krate("b"), held(&["two"])),
    ];
    let file = write("Intro\n", &crates);
    assert!(file.starts_with("Intro\n"), "{file}");
    assert!(file.contains("a 1.0.0: MIT [1] [2]\n"), "{file}");
    assert!(file.contains("b 1.0.0: MIT [2]\n"), "{file}");
    assert_eq!(file.matches("two").count(), 1);
}
