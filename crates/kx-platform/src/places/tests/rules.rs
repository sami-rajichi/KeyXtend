//! The shared table: the shipped one reads, a broken one is refused, temp names name their process, and a cloud row has
//! one base.

use super::*;
use kx_module_api::ports::is_box_name;

/// A small good table, whose lines `with` swaps.
const GOOD: &str = r#"
max_listed = 3
max_subfolders = 2
temp_start = "~"
temp_gap = "-"
temp_end = ".tmp"
temp_stale_s = 60
"#;

/// `GOOD` with the line `line` swapped for `new`.
fn with(line: &str, new: &str) -> String {
    assert!(GOOD.contains(line), "{line}");
    GOOD.replace(line, new)
}

#[test]
fn each_write_gets_its_own_temp_name_which_names_its_process_and_is_no_box() {
    let t = shipped();
    let names = [t.temp_name(7, 0), t.temp_name(7, 1), t.temp_name(8, 0)];
    assert!(names[0] != names[1] && names[0] != names[2] && names[1] != names[2]);
    for name in &names {
        let plain = one_name(name) && !is_box_name(name);
        assert!(plain && *name != box_file(), "{name}");
    }
    assert_eq!(t.temp_owner(&names[0]), Some(7));
    assert_eq!(t.temp_owner(&names[2]), Some(8));
    let widest = t.temp_name(u32::MAX, u64::MAX);
    assert_eq!(t.temp_owner(&widest), Some(u32::MAX));
    let others = [
        box_file(),
        format!("~{}.tmp", box_file()),
        names[0].replace('7', "x"),
        names[0].replacen(&t.temp_end, "", 1),
        format!("a{}", names[0]),
    ];
    for other in others {
        assert_eq!(t.temp_owner(&other), None, "{other}");
    }
}

#[test]
fn a_table_with_no_limit_or_a_bad_temp_name_is_refused() {
    assert!(Rules::parse(GOOD).is_some());
    let bad = [
        with("max_listed = 3", "max_listed = 0"),
        with("max_subfolders = 2", "max_subfolders = 0"),
        with("temp_stale_s = 60", "temp_stale_s = 0"),
        with("temp_gap = \"-\"", "temp_gap = \"\""),
        with("temp_gap = \"-\"", "temp_gap = \"1\""),
        with("temp_end = \".tmp\"", "temp_end = \".kxbox\""),
        with("temp_end = \".tmp\"", "temp_end = \"/x\""),
        format!("extra = 1\n{GOOD}"),
    ];
    for text in bad {
        assert!(Rules::parse(&text).is_none(), "{text}");
    }
}

#[test]
fn a_cloud_row_has_one_base_plain_parts_and_no_empty_value() {
    let valid = |row: &str| toml::from_str::<Cloud>(row).unwrap().valid();
    for good in [
        "env = \"HOME\"",
        "label = \"Stick\"\nparts = [\"Box\"]",
        "name = \"Cloud\"\nenv = \"HOME\"\nparts = [\"a\", \"b\"]",
    ] {
        assert!(valid(good), "{good}");
    }
    for bad in [
        "name = \"Cloud\"",
        "env = \"\"",
        "name = \"\"\nenv = \"HOME\"",
        "env = \"HOME\"\nlabel = \"Stick\"",
        "env = \"HOME\"\nparts = [\"..\"]",
        "env = \"HOME\"\nparts = [\"a/b\"]",
        "env = \"HOME\"\nparts = [\"a\\\\b\"]",
    ] {
        assert!(!valid(bad), "{bad}");
    }
}

/// A table means the same on every system, though some read a backslash or a colon as plain letters.
#[test]
fn a_separator_or_a_drive_is_no_plain_name_on_any_system() {
    for bad in [
        "", ".", "..", "/x", "a/b", "a\\b", "\\x", "C:", "C:x", "ab:c",
    ] {
        assert!(!one_name(bad), "{bad}");
    }
    for good in ["Box", "kx-probe-", "~-1-2.tmp", "a b"] {
        assert!(one_name(good), "{good}");
    }
}

#[test]
fn a_call_keeps_only_the_errors_it_may_return() {
    let read = [PlaceError::Missing];
    assert_eq!(only(PlaceError::Missing, &read), PlaceError::Missing);
    assert_eq!(only(PlaceError::ReadOnly, &read), PlaceError::Io);
    assert_eq!(only(PlaceError::Full, &read), PlaceError::Io);
}

#[test]
fn an_error_becomes_the_ports_own_by_its_kind() {
    let host = stand::StandHost::default();
    for (kind, want) in [
        (ErrorKind::NotFound, PlaceError::Missing),
        (ErrorKind::StaleNetworkFileHandle, PlaceError::Missing),
        (ErrorKind::StorageFull, PlaceError::Full),
        (ErrorKind::QuotaExceeded, PlaceError::Full),
        (ErrorKind::PermissionDenied, PlaceError::ReadOnly),
        (ErrorKind::ReadOnlyFilesystem, PlaceError::ReadOnly),
        (ErrorKind::TimedOut, PlaceError::Io),
    ] {
        assert_eq!(host.error(&kind.into()), want, "{kind:?}");
    }
}
