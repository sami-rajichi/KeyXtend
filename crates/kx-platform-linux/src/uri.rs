//! `file` URIs, as the file manager is asked with and the clipboard's file lists hold: pure, so tested everywhere.

use serde::Deserialize;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::LazyLock;

/// The table, compiled in so it is never read from disk.
const TEXT: &str = include_str!("uri.toml");

/// The shipped table; a test proves it reads, and one that does not names no file.
static TABLE: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TEXT).ok());

/// The URI table (`uri.toml`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    scheme: String,
    keep: String,
    local: String,
}

/// The `file` URI of the absolute path `path`; `None` for another.
pub(crate) fn of_path(path: &[u8]) -> Option<String> {
    let t = TABLE.as_ref()?;
    if !path.starts_with(b"/") {
        return None;
    }
    let mut uri = t.scheme.clone();
    for &b in path {
        if b.is_ascii_alphanumeric() || t.keep.as_bytes().contains(&b) {
            uri.push(char::from(b));
        } else {
            let _ = write!(uri, "%{b:02X}");
        }
    }
    Some(uri)
}

/// The path a `file` URI names on this computer; `None` for any other URI, host or broken %XX.
pub(crate) fn to_path(uri: &str) -> Option<PathBuf> {
    let t = TABLE.as_ref()?;
    let rest = uri.strip_prefix(&t.scheme)?;
    let path = rest.strip_prefix(&t.local).unwrap_or(rest);
    if !path.starts_with('/') {
        return None;
    }
    let bytes = decoded(path.as_bytes())?;
    if bytes.contains(&0) {
        return None;
    }
    named(bytes).map(PathBuf::from)
}

/// `text` with each %XX read as its byte; `None` when one is broken.
fn decoded(text: &[u8]) -> Option<Vec<u8>> {
    let hex = |b: u8| {
        char::from(b)
            .to_digit(16)
            .and_then(|d| u8::try_from(d).ok())
    };
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text.iter().copied();
    while let Some(b) = rest.next() {
        out.push(if b == b'%' {
            hex(rest.next()?)? << 4 | hex(rest.next()?)?
        } else {
            b
        });
    }
    Some(out)
}

/// A file name of `bytes`, which on Unix may be any.
#[cfg(unix)]
#[allow(clippy::unnecessary_wraps, reason = "Other systems refuse some names.")]
fn named(bytes: Vec<u8>) -> Option<OsString> {
    use std::os::unix::ffi::OsStringExt;
    Some(OsString::from_vec(bytes))
}

/// A file name of `bytes`, where only text can be one.
#[cfg(not(unix))]
fn named(bytes: Vec<u8>) -> Option<OsString> {
    String::from_utf8(bytes).ok().map(OsString::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn a_path_s_bytes_outside_the_kept_ones_are_escaped() {
        let uri = of_path("/home/alex/Été 50%/ملف.txt".as_bytes()).unwrap();
        let want = "file:///home/alex/%C3%89t%C3%A9%2050%25/%D9%85%D9%84%D9%81.txt";
        assert_eq!(uri, want);
        assert_eq!(of_path(b"home"), None, "a relative path");
    }

    #[test]
    fn only_files_of_this_computer_have_a_path() {
        let path = |uri| to_path(uri).map(|p| p.to_string_lossy().into_owned());
        assert_eq!(path("file:///a%20b"), Some("/a b".to_owned()));
        assert_eq!(path("file://localhost/a"), Some("/a".to_owned()));
        for other in [
            "file://server/a",
            "https://a/b",
            "file:/a",
            "/a",
            "file:///a%2",
            "file:///a%zz",
            "file:///a%00",
        ] {
            assert_eq!(path(other), None, "{other}");
        }
    }

    proptest! {
        #[test]
        fn a_path_comes_back_from_its_uri(name in "[^\0]{0,40}") {
            let path = format!("/{name}");
            let back = of_path(path.as_bytes()).and_then(|u| to_path(&u));
            prop_assert_eq!(back, Some(PathBuf::from(path)));
        }
    }
}
