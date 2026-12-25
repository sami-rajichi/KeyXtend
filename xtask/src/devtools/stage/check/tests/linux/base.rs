//! A staged file may ask the system only for versions its base has: numbers no higher than its newest, and words it lists.

use super::*;

/// The passing stage where the file at `by` asks for `versions` too.
fn asking(by: &str, versions: &[&str]) -> Elfs {
    let files = passing().into_iter();
    let (_, links) = files.into_iter().find(|(path, _)| path == by).unwrap();
    let versions = versions.iter().map(ToString::to_string).collect();
    Elfs::new(&[(by, Links { versions, ..links })])
}

/// The refusal of `version`, asked for by the file at `by`, over the test table's base.
fn too_new(by: &str, version: &str) -> StageError {
    StageError::TooNew {
        by: shown(by),
        version: version.to_string(),
        base: linux_config().linux.base.unwrap().name,
    }
}

#[test]
fn any_staged_file_asking_for_more_than_the_base_has_is_refused() {
    let exe = program();
    for by in [
        exe.as_str(),
        "lib/libQt6Core.so.6",
        "plugins/platforms/libqxcb.so",
        "qml/QtQuick/libqtquick2plugin.so",
    ] {
        let stage = asking(by, &["GLIBC_2.4", "GLIBC_2.39"]);
        assert_eq!(refusal(stage.check()), Some(too_new(by, "GLIBC_2.39")));
    }
}

#[test]
fn versions_are_compared_as_numbers_within_their_own_family() {
    let exe = program();
    for has in [
        "GLIBC_2.35",
        "GLIBC_2.4",
        "GLIBC_2.2.5",
        "GLIBCXX_3.4.30",
        "GLIBCXX_3.4",
    ] {
        assert!(asking(&exe, &[has]).check().is_ok(), "{has}");
    }
    for lacks in [
        "GLIBC_2.36",
        "GLIBC_2.100",
        "GLIBC_3",
        "GLIBC_2.35.1",
        "GLIBCXX_3.4.31",
    ] {
        let refused = refusal(asking(&exe, &[lacks]).check());
        assert_eq!(refused, Some(too_new(&exe, lacks)));
    }
}

#[test]
fn a_family_off_the_table_is_not_judged() {
    let others = [
        "Qt_6.99",
        "ALSA_0.9.9",
        "V_0.5.0",
        "GLIBCX_9",
        "LIBDBUS_1_3",
    ];
    assert!(asking(&program(), &others).check().is_ok());
}

#[test]
fn a_version_named_by_a_word_passes_only_when_the_base_lists_it() {
    let exe = program();
    assert!(asking(&exe, &["GLIBCXX_TUNE_1"]).check().is_ok());
    for version in [
        "GLIBC_ABI_DT_RELR",
        "GLIBC_PRIVATE",
        "GLIBC_TUNE_1",
        "GLIBC_",
        "GLIBC_2.35x",
    ] {
        let refused = refusal(asking(&exe, &[version]).check());
        assert_eq!(refused, Some(too_new(&exe, version)));
    }
}
