//! What a write of ours offers: each target by name with its bytes, the token and the marks first; a file list's text,
//! read and written; and the part a read's bytes hold. Pure, so tested everywhere.

use super::Table;
use crate::uri;
use kx_module_api::ports::{ClipPart, ImageCodec};
use kx_module_api::{Redacted, Zeroizing};
use kx_platform::clip::{Kind, Write, text};
use std::path::PathBuf;

/// A line's end in a `text/uri-list` (RFC 2483).
const URI_BREAK: &str = "\r\n";
/// What starts a comment line in one.
const COMMENT: char = '#';

/// One target and its bytes, wiped when dropped.
pub(super) type Offered = (String, Zeroizing<Vec<u8>>);

/// The marks of a `write` with this run's `token`, then every target of `parts`; `None` when no target can hold them.
pub(super) fn offer(
    t: &Table,
    parts: &[ClipPart],
    write: Write,
    token: Option<&[u8]>,
) -> Option<Vec<Offered>> {
    let held: Vec<Offered> = parts.iter().flat_map(|p| targets(t, p)).collect();
    if held.is_empty() && !parts.is_empty() {
        return None;
    }
    let m = &t.marks;
    let bytes = |b: &[u8]| Zeroizing::new(b.to_vec());
    let mut all = Vec::new();
    if write != Write::Kept {
        all.extend(token.map(|held| (m.own.clone(), bytes(held))));
        all.push((m.hint.clone(), bytes(m.secret.as_bytes())));
    }
    if write == Write::Lent {
        all.push((m.lent.clone(), bytes(m.secret.as_bytes())));
    }
    all.extend(held);
    Some(all)
}

/// The targets that offer `part`; a Windows bitmap has none, as its PNG goes beside it.
fn targets(t: &Table, part: &ClipPart) -> Vec<Offered> {
    let n = &t.targets;
    let each = |names: &[String], bytes: &[u8]| -> Vec<Offered> {
        let one = |name: &String| (name.clone(), Zeroizing::new(bytes.to_vec()));
        names.iter().map(one).collect()
    };
    match part {
        ClipPart::Text(text) => each(&n.text, text.expose().as_bytes()),
        ClipPart::Html(b) => each(&n.html, b.expose()),
        ClipPart::Rtf(b) => each(&n.rtf, b.expose()),
        ClipPart::Image { codec, bytes } => match codec {
            ImageCodec::Png => each(&n.png, bytes.expose()),
            ImageCodec::Dib => Vec::new(),
        },
        ClipPart::Files(paths) => files(t, paths.expose(), each),
    }
}

/// A file list's targets: the URIs for every app, and the file managers' own list, which says copy and never move.
fn files(
    t: &Table,
    paths: &[PathBuf],
    each: impl Fn(&[String], &[u8]) -> Vec<Offered>,
) -> Vec<Offered> {
    let n = &t.targets;
    let uri = |p: &PathBuf| uri::of_path(p.as_os_str().as_encoded_bytes());
    let uris: Vec<String> = paths.iter().filter_map(uri).collect();
    if uris.is_empty() {
        return Vec::new();
    }
    let list: String = uris.iter().flat_map(|u| [u.as_str(), URI_BREAK]).collect();
    let own = format!("{}\n{}", n.copy_word, uris.join("\n"));
    let mut all = each(&n.files, list.as_bytes());
    all.extend(each(std::slice::from_ref(&n.file_list), own.as_bytes()));
    all
}

/// The files a `text/uri-list` names on this computer, in order; a line that names none is left out.
pub(super) fn paths(list: &[u8]) -> Vec<PathBuf> {
    let text = String::from_utf8_lossy(list);
    let lines = text
        .lines()
        .map(|l| l.trim_matches(|c: char| c.is_whitespace() || c == '\0'));
    lines
        .filter(|l| !l.starts_with(COMMENT))
        .filter_map(uri::to_path)
        .collect()
}

/// The part of `kind` that `bytes` hold; `None` when they hold nothing, no text, or no file of this computer.
pub(super) fn decoded(kind: Kind, bytes: Vec<u8>) -> Option<ClipPart> {
    if bytes.is_empty() {
        return None;
    }
    Some(match kind {
        Kind::Text => ClipPart::Text(Redacted::new(text(&bytes)?)),
        Kind::Html => ClipPart::Html(Redacted::new(bytes)),
        Kind::Rtf => ClipPart::Rtf(Redacted::new(bytes)),
        Kind::Image(codec) => ClipPart::Image {
            codec,
            bytes: Redacted::new(bytes),
        },
        Kind::Files => {
            let files = Some(paths(&bytes)).filter(|p| !p.is_empty())?;
            ClipPart::Files(Redacted::new(files))
        }
    })
}
