//! Tests that hold the release workflow and the actions and scripts it calls to the tables, and to the rules of
//! ADR-0120: which job has which right, no cache, no value from outside in a command, and every action pinned.

mod calls;
mod pins;
mod read;
mod rules;

use std::collections::{BTreeMap, BTreeSet};

use self::read::{commands, jobs, lines, under, values};
use super::*;
use crate::devtools::paths::join_rel;

const FLOW: &str = include_str!("../../../../../.github/workflows/release.yml");
const CI: &str = include_str!("../../../../../.github/workflows/ci.yml");
const ROUND: &str = include_str!("../../../../../.github/workflows/installer.yml");
/// Where the local actions are, and how a step names one.
const ACTIONS: &str = ".github/actions";
/// The condition of a job that may write.
const TAG_ONLY: &str = "github.ref_type == 'tag'";
/// What GitHub puts a value into a text by.
const FILLED: &str = "${{";

/// The project's file `rel`.
fn file(rel: &str) -> String {
    let path = join_rel(root(), rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Every local action the workflow takes, one by another too, with its text.
fn actions() -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut left = vec![FLOW.to_owned()];
    while let Some(text) = left.pop() {
        for used in values(&lines(&text), "uses:") {
            let Some(name) = used.strip_prefix(&format!("./{ACTIONS}/")) else {
                continue;
            };
            let text = file(&format!("{ACTIONS}/{name}/action.yml"));
            if found.insert(name.to_owned(), text.clone()).is_none() {
                left.push(text);
            }
        }
    }
    found
}

/// The workflow's text and its actions', each under its name.
fn texts() -> Vec<(String, String)> {
    let own = [("release.yml".to_owned(), FLOW.to_owned())];
    own.into_iter().chain(actions()).collect()
}

#[test]
fn a_pushed_tag_of_the_tables_form_starts_it() {
    let tags = values(&lines(FLOW), "tags:");
    assert_eq!(tags, [format!("[\"{}\"]", shipped().tag("*"))]);
}

#[test]
fn a_change_of_anything_it_takes_starts_a_trial() {
    let all = lines(FLOW);
    let paths = under(&all, "paths:").into_iter();
    let paths: BTreeSet<String> = paths
        .map(|l| l.trim().trim_start_matches("- ").to_owned())
        .collect();
    let mut want = BTreeSet::from([".github/workflows/release.yml".to_owned()]);
    want.extend(actions().keys().map(|a| format!("{ACTIONS}/{a}/**")));
    for command in commands(&all) {
        let words = command.split_whitespace();
        let script = words.map(|w| w.trim_start_matches("./"));
        let script = script.filter(|w| w.starts_with("packaging/"));
        want.extend(script.filter_map(|s| Some(format!("{}/**", s.rsplit_once('/')?.0))));
    }
    // The notes lie beside the release's own scripts.
    want.remove("packaging/release/ci/**");
    want.insert("packaging/release/**".to_owned());
    assert_eq!(paths, want);
}

#[test]
fn the_jobs_that_may_write_run_nothing_of_ours_and_no_secret_is_read() {
    let jobs = jobs(FLOW);
    for name in ["attest", "draft"] {
        let built = commands(&jobs[name])
            .into_iter()
            .find(|c| c.contains("cargo") || c.contains("rustup"));
        assert_eq!(built, None, "{name}");
    }
    for (name, text) in texts() {
        assert!(!text.contains("secrets."), "{name}");
    }
}

#[test]
fn no_value_from_outside_is_written_into_a_command() {
    for (name, text) in texts() {
        let filled = commands(&lines(&text))
            .into_iter()
            .find(|c| c.contains(FILLED));
        assert_eq!(filled, None, "{name}");
    }
}
