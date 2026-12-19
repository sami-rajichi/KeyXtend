//! The font table's systems: each system ships its own row's families only, and the table refuses a row for no system
//! or a system without a row.

use super::FontFiles;
use kx_module_api::HostOs;

/// A table with one bundled family and `rows` as its `[system]` table.
fn table(rows: &str) -> String {
    format!("[files]\n\"Rubik\" = [\"rubik/Rubik[wght].ttf\"]\n\n[system]\n{rows}")
}

/// A row for every system.
const ROWS: &str = "windows = [\"Segoe UI\"]\nmacos = []\nlinux = []\n";

#[test]
fn each_system_ships_its_own_rows_families_only() {
    let t = FontFiles::shipped().unwrap();
    assert!(t.ships(HostOs::Windows, "Segoe UI"));
    assert!(
        !t.ships(HostOs::Linux, "Segoe UI"),
        "Windows' font is not Linux's"
    );
    assert!(t.ships(HostOs::Linux, "Ubuntu Sans"));
    assert!(!t.ships(HostOs::MacOs, "Ubuntu Sans"));
    assert!(t.ships(HostOs::MacOs, ".AppleSystemUIFont"));
    assert!(
        !t.ships(HostOs::Windows, "Rubik"),
        "a bundled family ships with none"
    );
    assert_eq!(
        t.system(HostOs::Windows),
        ["Segoe UI Variable Text", "Segoe UI"]
    );
}

#[test]
fn a_row_for_no_system_or_a_system_without_a_row_is_refused() {
    let t = FontFiles::parse(&table(ROWS)).unwrap();
    assert_eq!(t.files("Rubik").map(<[String]>::len), Some(1));
    let odd = FontFiles::parse(&table(&format!("{ROWS}beos = [\"Chicago\"]\n"))).unwrap_err();
    assert!(odd.why.contains("system.beos"), "{}", odd.why);
    let short = FontFiles::parse(&table("windows = [\"Segoe UI\"]\n")).unwrap_err();
    assert!(short.why.contains("macos"), "{}", short.why);
}
