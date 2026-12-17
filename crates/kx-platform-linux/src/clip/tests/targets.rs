//! Which targets a copy is read from.

use super::super::targets::Formats;
use super::table;
use kx_module_api::ports::ImageCodec;
use kx_platform::clip::{Kind, Want};
use std::cell::RefCell;

/// The atoms of the names a test asked about, numbered from 1 in the order they came.
#[derive(Default)]
struct Atoms(RefCell<Vec<String>>);

impl Atoms {
    fn of(&self, name: &str) -> u32 {
        let mut all = self.0.borrow_mut();
        let at = all.iter().position(|n| n == name).unwrap_or_else(|| {
            all.push(name.to_owned());
            all.len() - 1
        });
        u32::try_from(at + 1).unwrap()
    }

    fn formats(&self) -> Formats {
        Formats::of(table(), |n| Some(self.of(n))).unwrap()
    }

    fn all(&self, names: &[&str]) -> Vec<u32> {
        names.iter().map(|n| self.of(n)).collect()
    }
}

#[test]
fn a_copy_is_read_once_per_kind_from_its_first_known_target() {
    let a = Atoms::default();
    let held = a.all(&[
        "text/plain",
        "UTF8_STRING",
        "text/html",
        "image/png",
        "application/x-mine",
    ]);
    let want = |kind, name| Want {
        kind,
        format: a.of(name),
    };
    let picked = vec![
        want(Kind::Html, "text/html"),
        want(Kind::Text, "UTF8_STRING"),
        want(Kind::Image(ImageCodec::Png), "image/png"),
    ];
    assert_eq!(a.formats().pick(&held), picked);
    assert_eq!(a.formats().text(&held), Some(a.of("UTF8_STRING")));
}

#[test]
fn a_file_list_goes_alone_though_its_paths_come_as_text_too() {
    let a = Atoms::default();
    let held = a.all(&[
        "UTF8_STRING",
        "text/uri-list",
        "x-special/gnome-copied-files",
    ]);
    let files = Want {
        kind: Kind::Files,
        format: a.of("text/uri-list"),
    };
    assert_eq!(a.formats().pick(&held), [files]);
}

#[test]
fn a_copy_of_unknown_targets_alone_gives_nothing() {
    let a = Atoms::default();
    let held = a.all(&["application/x-mine"]);
    assert_eq!(a.formats().pick(&held), []);
    assert_eq!(a.formats().text(&held), None);
}

#[test]
fn a_target_the_server_will_not_name_gives_no_table() {
    assert!(Formats::of(table(), |n| (n != "text/html").then_some(1)).is_none());
}
