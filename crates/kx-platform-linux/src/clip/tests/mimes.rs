use super::table;
use crate::clip::mimes::Mimes;
use kx_platform::clip::{Kind, Want};

/// The shipped names.
fn mimes() -> Mimes {
    Mimes::of(table()).expect("every format and mark has a name")
}

/// Mime names as an offer lists them.
fn offered(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn each_mark_is_numbered_by_its_own_name() {
    let (m, marks) = (mimes(), &table().marks);
    assert_eq!(m.name(m.own), Some(marks.own.as_str()));
    assert_eq!(m.name(m.hint), Some(marks.hint.as_str()));
    assert_eq!(m.name(m.lent), Some(marks.lent.as_str()));
    assert_eq!(m.name(u32::MAX), None);
}

#[test]
fn an_offer_is_read_by_the_names_we_know_the_richest_first() {
    let m = mimes();
    let held = m.held(&offered(&[
        "application/x-other",
        "text/plain;charset=utf-8",
        "text/html",
    ]));
    assert_eq!(held.len(), 2, "the unknown name is left out");
    let kinds: Vec<Kind> = m.formats.pick(&held).iter().map(|w| w.kind).collect();
    assert_eq!(kinds, [Kind::Html, Kind::Text]);
    let text = m.formats.text(&held).and_then(|id| m.name(id));
    assert_eq!(text, Some("text/plain;charset=utf-8"));
}

#[test]
fn a_file_list_goes_alone_and_a_mark_is_seen_by_its_number() {
    let m = mimes();
    let held = m.held(&offered(&[
        "text/plain",
        "text/uri-list",
        &table().marks.hint,
    ]));
    let picked = m.formats.pick(&held);
    let Some(Want { kind, format }) = picked.first().copied() else {
        panic!("a file list is read");
    };
    assert_eq!((picked.len(), kind), (1, Kind::Files));
    assert_eq!(m.name(format), Some("text/uri-list"));
    assert!(held.contains(&m.hint) && !held.contains(&m.own));
}
