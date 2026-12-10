//! F6: no user text names a system outside its own per-host key (ADR-0065): in every `text_ext` file under a folder
//! named `text_dir`, a message's, term's or attribute's text that names a `host_words` word, its later lines too, sits
//! under a key ending in that word's suffix. Comments are not user texts, and scanned folders with no text file fail.

use std::fs;
use std::path::{Path, PathBuf};

use super::bridges::whole;
use super::files::{Pick, relative_place, walk_dir};
use super::{F6, Severity, Violation};
use crate::config::HostWord;
use crate::workspace::Workspace;

/// What starts a comment line, at its start.
const COMMENT: char = '#';
/// What starts an attribute's name.
const ATTRIBUTE: char = '.';
/// What ends a key.
const EQUALS: char = '=';

/// F6: every user text names a host word only under that word's per-host key; with scanned folders on disk but no
/// text file, it reads nothing, which is an error.
pub(crate) fn f6_host_words(ws: &Workspace) -> Vec<Violation> {
    let files = text_files(ws);
    let scanned = ws
        .tidy
        .scan_dirs
        .iter()
        .any(|d| ws.root_dir.join(d).is_dir());
    if files.is_empty() && scanned {
        let (dir, ext) = (&ws.tidy.text_dir, &ws.tidy.text_ext);
        return vec![error(
            dir,
            format!("found no .{ext} file in a {dir} folder"),
        )];
    }
    files.iter().flat_map(|f| check_file(f, ws)).collect()
}

/// Every text file under a text folder in the scanned folders, in name order. A folder that cannot be read is F1's to
/// report.
fn text_files(ws: &Workspace) -> Vec<PathBuf> {
    let (exts, mut files, mut ignored) = ([ws.tidy.text_ext.clone()], Vec::new(), Vec::new());
    let pick = Pick {
        exts: &exts,
        skip: &ws.tidy.skip_dirs,
    };
    for dir in &ws.tidy.scan_dirs {
        walk_dir(
            &ws.root_dir.join(dir),
            &ws.root_dir,
            &pick,
            &mut files,
            &mut ignored,
        );
    }
    let texts = |f: &PathBuf| in_text_dir(f, &ws.root_dir, &ws.tidy.text_dir);
    files.retain(texts);
    files.sort();
    files
}

/// True when a folder between `root` and file `path` is named `dir`.
fn in_text_dir(path: &Path, root: &Path, dir: &str) -> bool {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.parent()
        .is_some_and(|p| p.components().any(|c| c.as_os_str() == dir))
}

/// One violation per line of `path` that names a host word outside its per-host key. An unreadable file is F1's.
fn check_file(path: &Path, ws: &Workspace) -> Vec<Violation> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let place = relative_place(path, &ws.root_dir);
    let mut key = String::new();
    let mut found = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let Some(said) = read(line, &mut key) else {
            continue;
        };
        let named = ws.tidy.host_words.iter().find(|h| names(said, &key, h));
        if let Some(h) = named {
            let message = format!("names {} outside a key ending in {}", h.word, h.suffix);
            found.push(error(&format!("{place}:{}", at + 1), message));
        }
    }
    found
}

/// The text `line` says, with `key` moved to the key it starts; `None` for a comment.
fn read<'a>(line: &'a str, key: &mut String) -> Option<&'a str> {
    if line.starts_with(COMMENT) {
        return None;
    }
    let head = if line.starts_with(char::is_whitespace) {
        line.trim_start().strip_prefix(ATTRIBUTE)
    } else {
        Some(line)
    };
    match head.and_then(|h| h.split_once(EQUALS)) {
        Some((name, said)) => {
            name.trim().clone_into(key);
            Some(said)
        }
        None => Some(line),
    }
}

/// True when `said` names `host`'s word and `key` is not its per-host key.
fn names(said: &str, key: &str, host: &HostWord) -> bool {
    let word = &host.word;
    let named = said
        .match_indices(word.as_str())
        .any(|(at, _)| whole(said, at, word.len()));
    named && !key.ends_with(host.suffix.as_str())
}

/// An F6 error at `place`.
fn error(place: &str, message: String) -> Violation {
    Violation {
        rule: F6,
        place: place.to_string(),
        message,
        severity: Severity::Error,
    }
}

#[cfg(test)]
mod tests;
