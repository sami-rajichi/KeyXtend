//! F7 on a made-up QML folder: each way to walk an object's names fails, while a list written out, a loop over a list
//! and a comment pass; reading no file fails, and the shipped config bans each way that JavaScript has.

use std::fs;

use super::*;
use crate::config::TidyConfig;
use crate::test_support::{TempDir, tidy_config};
use crate::tidy::testkit::WorkspaceBuilder;

/// The made-up QML folder, as the trimmed config names it.
const QML: &str = "crates/kx-ui/qml";

/// F7's findings on a workspace holding `files` (a path from its root, then its text), by place.
fn found(label: &str, files: &[(&str, &str)]) -> Vec<String> {
    let dir = TempDir::new(label);
    for (rel, text) in files {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let ws = WorkspaceBuilder::new()
        .root(dir.path().to_path_buf())
        .build();
    let found = f7_name_walks(&ws);
    let own = |v: &Violation| v.rule == F7 && v.severity == Severity::Error;
    assert!(found.iter().all(own));
    found.into_iter().map(|v| v.place).collect()
}

/// The lines, from 1, that F7 finds in a QML file holding `text`.
fn lines(label: &str, text: &str) -> Vec<String> {
    let rel = format!("{QML}/Names.qml");
    let places = found(label, &[(&rel, text)]);
    let line = |p: String| p.strip_prefix(&format!("{rel}:")).map(str::to_owned);
    places.into_iter().filter_map(line).collect()
}

#[test]
fn each_way_to_walk_an_objects_names_fails() {
    let bad = "QtObject {\n    property var a: Object.values(names)\n    property var b: Object.keys(names).map(k => k)\n    \
               property var c: Object.entries(names)\n    function f() {\n        for (const k in names)\n            \
               g(k);\n        for (k in names) g(k);\n        for (let [a] in names) g(a);\n    }\n}\n";
    assert_eq!(lines("f7-bad", bad), ["2", "3", "4", "6", "8", "9"]);
}

#[test]
fn a_list_written_out_a_loop_over_one_and_a_comment_pass() {
    let good = "// Object.values(names) would be sorted, as for (k in names) is.\nQtObject {\n    \
                property var a: [names.save, names.back] // not Object.keys(names)\n    \
                property var b: Object.assign({}, a)\n    property bool c: \"x\" in b\n    \
                property var d: MyObject.valuesOf(a)\n    function f() {\n        \
                for (const k of a) g(k in b);\n        for (let i = 0; i < 3; i++) g(i);\n    }\n}\n";
    assert_eq!(lines("f7-good", good), [""; 0]);
}

#[test]
fn a_script_beside_the_qml_is_read_and_a_quick_test_is_not() {
    let bad = "const all = Object.values(names);\n";
    let (script, test) = (format!("{QML}/more/kit.js"), "crates/kx-ui/qmltest/kit.js");
    let files = [(script.as_str(), bad), (test, bad)];
    assert_eq!(found("f7-script", &files), [format!("{script}:1")]);
}

#[test]
fn reading_no_file_fails() {
    assert_eq!(found("f7-none", &[("tools/kx-a/x.txt", "")]), [QML]);
}

#[test]
fn the_shipped_config_reads_the_apps_qml_and_bans_each_way() {
    let manifest: toml::Table = toml::from_str(include_str!("../../../../Cargo.toml")).unwrap();
    let shipped: TidyConfig = manifest["workspace"]["metadata"]["tidy"]
        .clone()
        .try_into()
        .unwrap();
    let trimmed = tidy_config();
    let of = |c: TidyConfig| [c.qml_dirs, c.qml_extensions, c.name_walks];
    assert_eq!(of(shipped), of(trimmed));
}
