//! What our writes offer, and a file list's text.

use super::super::offer::{decoded, offer, paths};
use super::table;
use kx_module_api::Redacted;
use kx_module_api::ports::{ClipPart, ImageCodec};
use kx_platform::clip::{Kind, Write};
use std::path::{Path, PathBuf};

const TOKEN: &[u8] = b"0123456789abcdef";

fn text(text: &str) -> ClipPart {
    ClipPart::Text(Redacted::new(text.to_owned()))
}

/// The targets a write of `parts` offers, with their bytes as text.
fn offered(
    parts: &[ClipPart],
    write: Write,
    token: Option<&[u8]>,
) -> Option<Vec<(String, String)>> {
    let all = offer(table(), parts, write, token)?;
    let plain = |(name, bytes): &(String, _)| {
        let bytes: &Vec<u8> = bytes;
        (name.clone(), String::from_utf8_lossy(bytes).into_owned())
    };
    Some(
        all.iter()
            .map(|(n, b)| plain(&(n.clone(), b.to_vec())))
            .collect(),
    )
}

/// The names alone.
fn names(all: &[(String, String)]) -> Vec<&str> {
    all.iter().map(|(n, _)| n.as_str()).collect()
}

#[test]
fn a_hidden_write_puts_the_token_and_the_hint_before_its_text() {
    let m = &table().marks;
    let all = offered(&[text("مرحبا")], Write::Hidden, Some(TOKEN)).unwrap();
    let mut want = vec![m.own.as_str(), m.hint.as_str()];
    want.extend(table().targets.text.iter().map(String::as_str));
    assert_eq!(names(&all), want);
    assert_eq!(all[1].1, m.secret);
    assert_eq!(all[2].1, "مرحبا");
}

#[test]
fn a_lent_write_says_so_and_a_kept_one_carries_no_mark() {
    let m = &table().marks;
    let lent = offered(&[text("a")], Write::Lent, Some(TOKEN)).unwrap();
    assert_eq!(names(&lent)[..3], [&*m.own, &*m.hint, &*m.lent]);
    let kept = offered(&[text("a")], Write::Kept, Some(TOKEN)).unwrap();
    assert!(names(&kept).iter().eq(table().targets.text.iter()));
    let bare = offered(&[text("a")], Write::Hidden, None).unwrap();
    assert_eq!(
        names(&bare)[0],
        m.hint,
        "without a token the hint still hides it"
    );
}

#[test]
fn files_go_as_uris_and_as_the_file_managers_copy() {
    let files = vec![PathBuf::from("/home/alex/a b.txt"), PathBuf::from("/tmp/é")];
    let all = offered(
        &[ClipPart::Files(Redacted::new(files.clone()))],
        Write::Kept,
        None,
    )
    .unwrap();
    let uris = "file:///home/alex/a%20b.txt\r\nfile:///tmp/%C3%A9\r\n";
    assert_eq!(all[0], ("text/uri-list".to_owned(), uris.to_owned()));
    let own = "copy\nfile:///home/alex/a%20b.txt\nfile:///tmp/%C3%A9";
    assert_eq!(
        all[1],
        ("x-special/gnome-copied-files".to_owned(), own.to_owned())
    );
    assert_eq!(paths(all[0].1.as_bytes()), files, "the list reads back");
}

#[test]
fn a_picture_goes_as_png_and_one_nothing_can_hold_is_refused() {
    let image = |codec| ClipPart::Image {
        codec,
        bytes: Redacted::new(b"x".to_vec()),
    };
    let both = [image(ImageCodec::Png), image(ImageCodec::Dib)];
    assert_eq!(
        names(&offered(&both, Write::Kept, None).unwrap()),
        ["image/png"]
    );
    assert_eq!(
        offered(&both[1..], Write::Kept, None),
        None,
        "a Windows bitmap alone"
    );
    assert_eq!(offered(&[], Write::Kept, None), Some(Vec::new()), "a clear");
}

#[test]
fn a_file_list_skips_comments_other_hosts_and_a_closing_nul() {
    let list = b"# from a test\r\nfile:///a\r\nhttps://example.com/b\r\nfile://server/c\r\n\r\nfile:///d\0";
    assert_eq!(paths(list), [Path::new("/a"), Path::new("/d")]);
}

#[test]
fn bytes_read_back_into_the_part_their_kind_names() {
    assert_eq!(decoded(Kind::Text, b"hi".to_vec()), Some(text("hi")));
    let png = decoded(Kind::Image(ImageCodec::Png), vec![1, 2]);
    assert!(matches!(
        png,
        Some(ClipPart::Image {
            codec: ImageCodec::Png,
            ..
        })
    ));
    let files = decoded(Kind::Files, b"file:///tmp/a\r\n".to_vec());
    assert_eq!(
        files,
        Some(ClipPart::Files(Redacted::new(vec![PathBuf::from(
            "/tmp/a"
        )])))
    );
}

#[test]
fn nothing_no_text_or_no_file_of_ours_reads_as_no_part() {
    assert_eq!(decoded(Kind::Html, Vec::new()), None);
    assert_eq!(decoded(Kind::Text, vec![0, 0]), None, "NULs alone");
    assert_eq!(
        decoded(Kind::Files, b"https://example.org/a".to_vec()),
        None
    );
}
