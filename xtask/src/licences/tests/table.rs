//! The project's own table, and what its reader refuses.

use super::super::LicenceError;
use super::super::table::Table;

/// The two systems that have a stage.
const SYSTEMS: [&str; 2] = ["windows", "linux"];

/// The project's table.
fn table() -> Table {
    Table::load().unwrap()
}

/// What reading the project's table says after `from` became `to` in it.
fn changed(from: &str, to: &str) -> Result<Table, LicenceError> {
    let text = include_str!("../../../notices.toml");
    assert!(text.contains(from), "{from}");
    Table::parse(&text.replacen(from, to, 1))
}

#[test]
fn the_projects_table_plans_each_file_once_on_every_system() {
    for system in SYSTEMS {
        let names = table().planned(system);
        for name in [
            "README.txt",
            "rust-crates.txt",
            "qt-parts.txt",
            "LGPL-3.0.txt",
        ] {
            let found = names.iter().filter(|n| *n == name).count();
            assert_eq!(found, 1, "{name} on {system}");
        }
    }
}

#[test]
fn a_part_of_one_system_is_planned_there_alone() {
    let [windows, linux] = SYSTEMS.map(|s| table().planned(s));
    let icu = "icu.txt".to_string();
    assert!(linux.contains(&icu) && !windows.contains(&icu));
}

#[test]
fn the_staged_parts_are_covered_and_a_stranger_is_not() {
    let table = table();
    for (system, path) in [
        ("windows", "vcruntime140_1.dll"),
        ("windows", "ggml-cpu-x64.dll"),
        ("windows", "keyxtend.exe"),
        ("windows", "keyxtend-setup.exe"),
        ("windows", "words/en.kxw"),
        ("linux", "libggml-base.so.1"),
        ("linux", "lib/libicudata.so.73"),
        ("linux", "voice/check-en.wav"),
    ] {
        assert!(table.covers(system, path), "{path}");
    }
    for (system, path) in [
        ("windows", "stranger.dll"),
        ("windows", "keyxtend.exe.bak"),
        ("windows", "keyxtend.exe.signing"),
        ("linux", "vcruntime140.dll"),
        ("windows", "lib/libicudata.so.73"),
    ] {
        assert!(!table.covers(system, path), "{path}");
    }
}

#[test]
fn a_table_with_an_unplain_name_a_shared_one_or_a_place_outside_is_refused() {
    for (from, to) in [
        ("\"README.txt\"", "\"../README.txt\""),
        ("\"rust-crates.txt\"", "\"README.txt\""),
        ("\"rubik.txt\"", "\"lucide.txt\""),
        ("\"licenses/icu/LICENSE\"", "\"../LICENSE\""),
        ("folder = \"licenses\"", "folder = \"a/b\""),
        ("licence = \"OFL-1.1\"", "licence = \" \""),
        ("\"Zlib\" = [\"Zlib\"]", "\"Zlib\" = []"),
        ("files = [\"licence\",", "files = [\" \","),
        ("systems = [\"linux\"]", "systems = [\"amiga\"]"),
    ] {
        let read = changed(from, to);
        assert!(matches!(read, Err(LicenceError::Table(_))), "{to}");
    }
}

#[test]
fn a_part_without_a_file_must_say_what_it_covers() {
    let (from, to) = ("covers = [\"words/*\"]", "covers = []");
    assert!(matches!(changed(from, to), Err(LicenceError::Table(_))));
}
