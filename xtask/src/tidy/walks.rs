//! F7: the app's QML makes no list out of an object's names. The compiled QML keeps such an object as a map sorted by
//! name, so its list stands on the screen in another order than in the source, and than in the uncompiled Quick tests.

use std::fs;
use std::path::Path;

use super::bridges::whole;
use super::files::{Pick, relative_place, scanned, walk_dir};
use super::{F7, Severity, Violation};
use crate::workspace::Workspace;

/// What starts a comment up to the line's end; the app's QML has no other kind.
const COMMENT: &str = "//";
/// A loop's first word, and the word that makes it one over names.
const LOOP: &str = "for";
const IN: &str = "in";
/// The word that makes a loop one over a list, whatever its list holds.
const OF: &str = "of";

/// F7: no file under `qml_dirs` calls one of `name_walks` or loops over names; with scanned folders on disk but no QML,
/// it reads nothing, which is an error.
pub(crate) fn f7_name_walks(ws: &Workspace) -> Vec<Violation> {
    let dirs = ws.tidy.qml_dirs.iter();
    dirs.flat_map(|dir| check_dir(dir, ws)).collect()
}

/// F7 violations under the folder `dir`, in name order.
fn check_dir(dir: &str, ws: &Workspace) -> Vec<Violation> {
    let pick = Pick {
        exts: &ws.tidy.qml_extensions,
        skip: &ws.tidy.skip_dirs,
    };
    let (mut files, mut found) = (Vec::new(), Vec::new());
    walk_dir(
        &ws.root_dir.join(dir),
        &ws.root_dir,
        &pick,
        &mut files,
        &mut found,
    );
    if files.is_empty() && scanned(ws) {
        let exts = ws.tidy.qml_extensions.join(" or .");
        found.push(error(dir, format!("found no .{exts} file")));
    }
    files.sort();
    found.extend(files.iter().flat_map(|f| check_file(f, ws)));
    found
}

/// One violation per line of `path` that walks an object's names. An unreadable file is F1's.
fn check_file(path: &Path, ws: &Workspace) -> Vec<Violation> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let place = relative_place(path, &ws.root_dir);
    let lines = text.lines().enumerate();
    let walk = |(at, line)| {
        let walk = walk(line, &ws.tidy.name_walks)?;
        let message = format!("{walk} gives names sorted once compiled; write the list out");
        Some(error(&format!("{place}:{}", at + 1), message))
    };
    lines.filter_map(walk).collect()
}

/// How `line` walks an object's names, if it does: by one of the `calls`, or by a loop.
fn walk<'a>(line: &str, calls: &'a [String]) -> Option<&'a str> {
    let code = line.split_once(COMMENT).map_or(line, |(code, _)| code);
    let called = calls.iter().find(|c| at_word(code, c).is_some());
    let looped = || loops(code).then_some("a for-in loop");
    called.map(String::as_str).or_else(looped)
}

/// What follows the first whole `word` in `code`.
fn at_word<'a>(code: &'a str, word: &str) -> Option<&'a str> {
    let mut all = code.match_indices(word);
    let (at, _) = all.find(|&(at, _)| whole(code, at, word.len()))?;
    Some(&code[at + word.len()..])
}

/// True when a loop in `code` goes over an object's names.
fn loops(code: &str) -> bool {
    let head = at_word(code, LOOP).and_then(|rest| rest.trim_start().strip_prefix('('));
    let head = head.and_then(|h| h.split([')', ';']).next());
    head.is_some_and(|h| at_word(h, IN).is_some() && at_word(h, OF).is_none())
}

/// An F7 error at `place`.
fn error(place: &str, message: String) -> Violation {
    Violation {
        rule: F7,
        place: place.to_owned(),
        message,
        severity: Severity::Error,
    }
}

#[cfg(test)]
mod tests;
