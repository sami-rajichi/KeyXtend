//! What our writes offer.

use super::super::offer::{Item, items};
use super::table;
use kx_module_api::Redacted;
use kx_module_api::ports::{ClipPart, ImageCodec};
use kx_platform::clip::Write;
use std::path::PathBuf;

const TOKEN: &[u8] = b"0123456789abcdef";

fn text(text: &str) -> ClipPart {
    ClipPart::Text(Redacted::new(text.to_owned()))
}

/// The items of a write of `parts`, each path named as a plain URL.
fn offered(parts: &[ClipPart], write: Write, token: Option<&[u8]>) -> Option<Vec<Item>> {
    items(table(), parts, write, token, |p| {
        Some(format!("file://{}", p.to_str()?))
    })
}

/// The names alone.
fn names(item: &Item) -> Vec<&str> {
    item.iter().map(|(n, _)| n.as_str()).collect()
}

#[test]
fn a_hidden_write_puts_the_token_and_the_hints_before_its_text() {
    let t = table();
    let all = offered(&[text("مرحبا")], Write::Hidden, Some(TOKEN)).unwrap();
    let mut want = vec![t.marks.own.as_str()];
    want.extend(
        t.marks
            .hints
            .iter()
            .chain(&t.types.text)
            .map(String::as_str),
    );
    assert_eq!(all.len(), 1);
    assert_eq!(names(&all[0]), want);
    assert_eq!(all[0][0].1.as_slice(), TOKEN);
    assert_eq!(all[0].last().unwrap().1.as_slice(), "مرحبا".as_bytes());
}

#[test]
fn a_lent_write_says_so_and_a_kept_one_carries_no_mark() {
    let t = table();
    let lent = offered(&[text("a")], Write::Lent, Some(TOKEN)).unwrap();
    assert!(names(&lent[0]).contains(&&*t.marks.lent));
    let hidden = offered(&[text("a")], Write::Hidden, None).unwrap();
    assert!(!names(&hidden[0]).contains(&&*t.marks.lent));
    assert_eq!(names(&hidden[0])[0], t.marks.hints[0], "no token, yet hid");
    let kept = offered(&[text("a")], Write::Kept, Some(TOKEN)).unwrap();
    assert!(names(&kept[0]).iter().eq(t.types.text.iter()));
}

#[test]
fn each_file_is_an_item_of_its_own_and_the_first_carries_the_marks() {
    let files = vec![
        PathBuf::from("/a"),
        PathBuf::from("/b"),
        PathBuf::from("/c"),
    ];
    let part = [ClipPart::Files(Redacted::new(files))];
    let all = offered(&part, Write::Hidden, Some(TOKEN)).unwrap();
    let urls: Vec<&[u8]> = all.iter().map(|i| i.last().unwrap().1.as_slice()).collect();
    assert_eq!(urls, [b"file:///a", b"file:///b", b"file:///c"]);
    assert_eq!(names(&all[0])[0], table().marks.own);
    assert_eq!(names(&all[1]), [&*table().types.files[0]]);
}

#[test]
fn a_picture_goes_as_png_and_what_nothing_can_hold_is_refused() {
    let image = |codec| ClipPart::Image {
        codec,
        bytes: Redacted::new(b"x".to_vec()),
    };
    let both = [image(ImageCodec::Png), image(ImageCodec::Dib)];
    let all = offered(&both, Write::Kept, None).unwrap();
    assert!(names(&all[0]).iter().eq(table().types.png.iter()));
    assert_eq!(
        offered(&both[1..], Write::Kept, None),
        None,
        "a bitmap alone"
    );
    let lost = [ClipPart::Files(Redacted::new(vec![PathBuf::from("/a")]))];
    let none = items(table(), &lost, Write::Hidden, Some(TOKEN), |_| None);
    assert_eq!(none, None, "files with no URL, marks or not");
    assert_eq!(offered(&[], Write::Kept, None), Some(Vec::new()), "a clear");
}
