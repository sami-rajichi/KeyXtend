//! The clipboard's pure rules: the shipped table, its marks, and what a write of ours offers.

mod offer;

use super::{TABLE, Table};
use kx_platform::clip::Kind;

/// The shipped table.
fn table() -> &'static Table {
    TABLE.as_ref().expect("clip.toml reads")
}

fn held(names: &[&str]) -> Vec<String> {
    names.iter().map(|&n| n.to_owned()).collect()
}

#[test]
fn the_shipped_table_reads_and_holds_usable_values() {
    let t = table();
    assert!(t.marks.own_bytes >= 16, "a token no one guesses");
    assert!(t.watch.settle_ms > 0 && t.watch.settle_ms < t.watch.poll_ms);
    let skipped = |h: &String| t.marks.skip.contains(h);
    assert!(t.marks.hints.iter().all(skipped), "our hints are read back");
    assert!(t.types.formats().is_some());
}

#[test]
fn each_type_goes_by_a_number_of_its_own_and_back() {
    let types = &table().types;
    for name in types.all() {
        assert_eq!(types.name(types.number(name).unwrap()), Some(&**name));
    }
    assert_eq!(types.number("public.tiff"), None);
    assert_eq!(types.name(u32::MAX), None);
}

#[test]
fn a_copy_s_types_give_what_to_read_and_files_go_alone() {
    let types = &table().types;
    let picked = |names: &[&str]| {
        let wants = types.formats().unwrap().pick(&types.known(&held(names)));
        wants.iter().map(|w| w.kind).collect::<Vec<_>>()
    };
    let rich = ["public.utf8-plain-text", "public.html", "dyn.mine"];
    assert_eq!(picked(&rich), [Kind::Html, Kind::Text]);
    let files = ["public.file-url", "public.utf8-plain-text"];
    assert_eq!(picked(&files), [Kind::Files]);
    assert_eq!(picked(&["dyn.mine"]), []);
}

#[test]
fn a_copy_with_any_known_mark_or_our_lent_one_is_marked() {
    let m = &table().marks;
    for name in &m.skip {
        assert!(m.on(&held(&["public.utf8-plain-text", name])), "{name}");
    }
    assert!(m.on(&held(&[&m.lent])));
    assert!(!m.on(&held(&["public.utf8-plain-text", &m.own, &m.source])));
}
