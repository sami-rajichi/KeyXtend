//! The layout in front while the EIS keyboard says no group, as under GNOME before 49 and KDE: the desktop's own word,
//! and the group of the compositor's keymap that types as it.

use super::super::gnome::xkb;
use super::{FakeDesk, FakeFront, KXKBRC, Rig, gnome, id};
use crate::Desktop;
use crate::keymap::Keymap;
use crate::keymap::tests::{Kind, group, keymap, sym};
use crate::wayland::InFront;
use kx_module_api::ports::LayoutSource;
use std::sync::{Arc, Mutex};

/// A compositor's keymap whose key 24 types one of `letters` per group.
fn of(letters: &str) -> Keymap {
    let one = |c: char| group(Kind::Alpha, &[sym(c), sym(c.to_ascii_uppercase())]);
    keymap(vec![(24, letters.chars().map(one).collect())])
}

/// GNOME with US English, French and Arabic, `front` used last.
fn three(front: &str) -> Rig {
    Rig::new(FakeDesk {
        gnome: Some(xkb(&["us", "fr", "ara"])),
        mru: Mutex::new(Some(xkb(&[front]))),
        ..FakeDesk::default()
    })
}

/// The group of `map` the source for `desktop` over `rig` names, the EIS keyboard saying none.
fn named(rig: &Rig, desktop: Desktop, map: &Keymap) -> Option<u32> {
    let silent = Arc::new(FakeFront(None));
    rig.source(desktop, Some(silent)).group_in(map)
}

#[test]
fn gnome_names_the_group_by_the_shells_order() {
    let map = of("ufa");
    for (front, at) in [("us", 0), ("fr", 1), ("ara", 2)] {
        assert_eq!(named(&three(front), Desktop::Gnome, &map), Some(at));
    }
    assert_eq!(
        named(&three("ara"), Desktop::Gnome, &of("au")),
        Some(0),
        "found by its keys where the places differ"
    );
    assert_eq!(named(&three("fr"), Desktop::Gnome, &of("ua")), None);
}

#[test]
fn kde_names_the_group_by_kwins_word() {
    let on = |front| {
        Rig::new(FakeDesk {
            kxkbrc: Some(KXKBRC.into()),
            front,
            ..FakeDesk::default()
        })
    };
    let map = of("uf");
    assert_eq!(named(&on(Some(1)), Desktop::Kde, &map), Some(1));
    assert_eq!(
        named(&on(Some(7)), Desktop::Kde, &map),
        None,
        "past the list"
    );
    assert_eq!(named(&on(None), Desktop::Kde, &map), None);
    let silent = Arc::new(FakeFront(None));
    let source = on(Some(1)).source(Desktop::Kde, Some(silent));
    assert_eq!(source.foreground(), Some(id("fr")));
}

#[test]
fn two_layouts_that_type_alike_each_keep_their_own_place() {
    let rig = gnome(&["us", "us+intl"]);
    *rig.desk.mru.lock().unwrap() = Some(xkb(&["us+intl"]));
    assert_eq!(named(&rig, Desktop::Gnome, &of("uu")), Some(1));
}
