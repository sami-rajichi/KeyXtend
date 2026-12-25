//! Tests of the helper's codes: each has a define and a message in every language, and the script names no message a
//! language lacks.

use std::path::PathBuf;

use super::*;
use crate::dist::config::tests::shipped;
use crate::dist::script::LANG_DIR;

/// The installer's script folder, from xtask's own folder.
pub(crate) fn script_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../packaging/windows")
}

/// The languages every package speaks.
fn languages() -> Vec<String> {
    shipped().languages
}

#[test]
fn every_code_but_done_has_a_message_in_every_language() {
    let codes = all().unwrap();
    let done = sign::TABLE.clone().unwrap().codes.done;
    let reasons_map = shipped().windows.reasons;
    let joined = reasons(&codes, done, &reasons_map).unwrap();
    assert_eq!(joined.split(LIST_SEP).count(), codes.len() - 1, "{joined}");
    let names = reasons_map.values().map(String::as_str);
    check_texts(&script_dir().join(LANG_DIR), &languages(), &names).unwrap();
    for own in OWN {
        assert!(
            codes.iter().any(|(n, c)| n == own.0 && *c == own.1),
            "{own:?}"
        );
    }
}

#[test]
fn a_code_without_a_message_or_a_message_without_a_code_is_refused() {
    let codes = all().unwrap();
    let mut lacking = shipped().windows.reasons;
    lacking.remove("missing");
    assert!(reasons(&codes, 0, &lacking).is_err());
    let mut stray = shipped().windows.reasons;
    stray.insert("gone".into(), "FailRun".into());
    assert!(reasons(&codes, 0, &stray).is_err());
}

#[test]
fn a_define_joins_the_words_of_its_name() {
    assert_eq!(define("in_use"), "CodeInUse");
    assert_eq!(define("not_started"), "CodeNotStarted");
    assert_eq!(define("done"), "CodeDone");
}

#[test]
fn a_language_lacking_a_message_is_named() {
    let got = check_texts(
        &script_dir().join(LANG_DIR),
        &languages(),
        &["FailRun", "NoSuchText"].into_iter(),
    );
    assert_eq!(got, Err("the en texts lack NoSuchText".to_owned()));
}

/// Every name in `text` between `open` and the next `close`.
fn named<'a>(text: &'a str, open: &str, close: char) -> Vec<&'a str> {
    let after = text.split(open).skip(1);
    after.filter_map(|rest| rest.split(close).next()).collect()
}

#[test]
fn every_message_the_script_names_is_in_every_language() {
    let dir = script_dir();
    let mut code = std::fs::read_to_string(dir.join("keyxtend.iss")).unwrap();
    for entry in std::fs::read_dir(dir.join("code")).unwrap() {
        code.push_str(&std::fs::read_to_string(entry.unwrap().path()).unwrap());
    }
    let mut names = named(&code, "CustomMessage('", '\'');
    names.extend(named(&code, "{cm:", '}'));
    // The Settings entry's name is made from kx-ui's texts, not read from ours.
    names.retain(|n| *n != "SettingsName");
    assert!(!names.is_empty(), "the scan found no message");
    check_texts(&dir.join(LANG_DIR), &languages(), &names.into_iter()).unwrap();
}
