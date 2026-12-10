//! F6 on a made-up workspace: a user text naming Windows fails, in a message's value, an attribute or a line it runs
//! on to, while a per-host key, a comment, another word and a file outside a text folder pass; reading no text file
//! fails, and each shipped suffix ends its host's own texts.

use std::fs;

use super::*;
use crate::config::TidyConfig;
use crate::test_support::TempDir;
use crate::tidy::testkit::WorkspaceBuilder;
use kx_module_api::HostOs;

/// Where the made-up texts sit, inside a tool, as tidy scans the trimmed config's folders.
const TEXTS: &str = "tools/kx-a/i18n";

/// F6's findings on a workspace holding `files` (a path from its root, then its text), as (place, rule).
fn found(label: &str, files: &[(&str, &str)]) -> Vec<(String, &'static str)> {
    let dir = TempDir::new(label);
    for (rel, text) in files {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let ws = WorkspaceBuilder::new()
        .root(dir.path().to_path_buf())
        .build();
    let found = f6_host_words(&ws);
    assert!(found.iter().all(|v| v.severity == Severity::Error));
    found.into_iter().map(|v| (v.place, v.rule)).collect()
}

/// The place F6 gives line `line` of `rel`.
fn at(rel: &str, line: usize) -> (String, &'static str) {
    (format!("{rel}:{line}"), F6)
}

/// A text file in the made-up text folder.
fn text(name: &str) -> String {
    format!("{TEXTS}/{name}")
}

#[test]
fn a_file_naming_no_system_passes() {
    let good = "-app = KeyXtend\nkey =\n    .win = System key\n    .esc = Escape\nplain = Hello\n";
    assert_eq!(found("f6-good", &[(&text("en.ftl"), good)]), []);
}

#[test]
fn a_message_value_naming_windows_fails() {
    let bad = "plain = Hello\nrefused = Windows refused it.\n";
    let rel = text("en.ftl");
    assert_eq!(found("f6-value", &[(&rel, bad)]), [at(&rel, 2)]);
}

#[test]
fn an_attribute_or_its_next_line_naming_windows_fails() {
    let bad = "notice =\n    .hook = It failed, as Windows said no.\n    .run = Started inside an app,\n        where Windows hides it.\n";
    let rel = text("snip/fr.ftl");
    assert_eq!(found("f6-attr", &[(&rel, bad)]), [at(&rel, 2), at(&rel, 4)]);
}

#[test]
fn a_per_host_key_a_comment_and_another_word_pass() {
    let good = "## Following Windows, by mode.\n# Windows terms.\nkey =\n    .win-windows = Windows key\n    .run-windows = Started inside an app,\n        where Windows hides it.\n    .wins = The keyboard's windows\n    .shown = WindowsXP\n";
    assert_eq!(found("f6-pass", &[(&text("ar.ftl"), good)]), []);
}

#[test]
fn a_file_outside_a_text_folder_or_of_another_kind_is_not_read() {
    let bad = "refused = Windows refused it.\n";
    let good = text("en.ftl");
    let files = [
        (good.as_str(), "plain = Hello\n"),
        ("tools/kx-a/src/i18n.ftl", bad),
        ("tools/kx-a/docs/en.ftl", bad),
        ("tools/kx-a/i18n/notes.txt", bad),
    ];
    assert_eq!(found("f6-outside", &files), []);
}

#[test]
fn scanned_folders_with_no_text_file_fail() {
    let files = [("tools/kx-a/src/i18n.ftl", "plain = Hello\n")];
    let dir = crate::test_support::tidy_config().text_dir;
    assert_eq!(found("f6-none", &files), [(dir, F6)]);
}

/// ADR-0065: each shipped host word's suffix ends its host's own texts, as `HostOs::own` names them.
#[test]
fn each_shipped_host_words_suffix_ends_its_hosts_own_texts() {
    let manifest: toml::Table = toml::from_str(include_str!("../../../../Cargo.toml")).unwrap();
    let tidy: TidyConfig = manifest["workspace"]["metadata"]["tidy"]
        .clone()
        .try_into()
        .unwrap();
    assert!(!tidy.host_words.is_empty());
    for h in &tidy.host_words {
        let host = HostOs::ALL
            .into_iter()
            .find(|os| os.name() == h.word.to_lowercase());
        assert_eq!(
            host.map(|os| os.own("")),
            Some(h.suffix.clone()),
            "{}",
            h.word
        );
    }
}
