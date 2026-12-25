//! A small reader of GitHub's workflow files, by their lines and indents, for the shapes these files have.

use std::collections::BTreeMap;

/// What starts a comment, a list's item and a step's commands.
const COMMENT: char = '#';
const ITEM: &str = "- ";
const RUN: &str = "run:";
/// The text of a block that keeps its line ends, and of one that joins its lines.
const KEEPS: &str = "|";
const JOINS: &str = ">-";
/// How far a job's name stands from the line's start.
const JOB: usize = 2;

/// The lines of `text` that say something, without the comments between them.
pub(super) fn lines(text: &str) -> Vec<&str> {
    let said = |l: &&str| !l.trim().is_empty() && !l.trim_start().starts_with(COMMENT);
    text.lines().filter(said).collect()
}

/// How far `line` stands from its start, an item's dash counted as space.
fn indent(line: &str) -> usize {
    let text = line.trim_start().trim_start_matches(ITEM).trim_start();
    line.len() - text.len()
}

/// The lines after the one that is `head`, as far as they stand further in than it.
pub(super) fn under<'a>(lines: &[&'a str], head: &str) -> Vec<&'a str> {
    let Some(at) = lines.iter().position(|l| l.trim() == head) else {
        return Vec::new();
    };
    let deep = indent(lines[at]);
    let inside = lines[at + 1..].iter().take_while(|l| indent(l) > deep);
    inside.copied().collect()
}

/// Each job's lines, by its name.
pub(super) fn jobs(text: &str) -> BTreeMap<&str, Vec<&str>> {
    let mut jobs = BTreeMap::new();
    let mut last = "";
    for line in under(&lines(text), "jobs:") {
        if indent(line) == JOB {
            last = line.trim().trim_end_matches(':');
            jobs.insert(last, Vec::new());
        } else if let Some(job) = jobs.get_mut(last) {
            job.push(line);
        }
    }
    jobs
}

/// The value after each `key`, on its own line or as an item's first.
pub(super) fn values<'a>(lines: &[&'a str], key: &str) -> Vec<&'a str> {
    let own = lines
        .iter()
        .map(|l| l.trim_start().trim_start_matches(ITEM));
    own.filter_map(|l| l.strip_prefix(key))
        .map(str::trim)
        .collect()
}

/// Every command of the steps in `lines`, one a line.
pub(super) fn commands(lines: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let own = line.trim_start().trim_start_matches(ITEM);
        let Some(first) = own.strip_prefix(RUN).map(str::trim) else {
            continue;
        };
        let deep = indent(line);
        let block = lines[at + 1..].iter().take_while(|l| indent(l) > deep);
        let block = block.map(|l| l.trim().to_owned());
        match first {
            KEEPS => found.extend(block),
            JOINS => found.push(block.collect::<Vec<_>>().join(" ")),
            one => found.push(one.to_owned()),
        }
    }
    found
}

/// The lines that stand first under the one that is `head`, each without what is in it.
pub(super) fn keys<'a>(lines: &[&'a str], head: &str) -> Vec<&'a str> {
    let inside = under(lines, head);
    let first = inside.first().map_or(0, |l| indent(l));
    let own = inside.into_iter().filter(|l| indent(l) == first);
    own.map(str::trim).collect()
}

/// The steps of `lines`, each with its own lines.
pub(super) fn steps<'a>(lines: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut steps: Vec<Vec<&str>> = Vec::new();
    for line in under(lines, "steps:") {
        if line.trim_start().starts_with("- ") {
            steps.push(Vec::new());
        }
        if let Some(step) = steps.last_mut() {
            step.push(line);
        }
    }
    steps
}

/// What the steps of `lines` do, in their order: each action they take and each command.
pub(super) fn doings(lines: &[&str]) -> Vec<String> {
    let done = |step: Vec<&str>| {
        let used = values(&step, "uses:").into_iter().map(str::to_owned);
        used.chain(commands(&step)).collect::<Vec<_>>()
    };
    steps(lines).into_iter().flat_map(done).collect()
}

#[test]
fn the_reader_finds_what_a_workflow_holds() {
    let text = "on: x\njobs:\n  a:\n    # no\n    steps:\n      - run: one 1\n      - id: x\n        run: |\n          two\n\n          three\n      - run: >-\n          four\n          five\n  b:\n    if: y\n";
    let jobs = jobs(text);
    assert_eq!(jobs.keys().copied().collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(commands(&jobs["a"]), ["one 1", "two", "three", "four five"]);
    assert_eq!(values(&jobs["b"], "if:"), ["y"]);
    assert_eq!(under(&jobs["a"], "steps:").len(), 8);
    assert_eq!(doings(&jobs["a"]), commands(&jobs["a"]));
    assert_eq!(keys(&lines(text), "jobs:"), ["a:", "b:"]);
}
