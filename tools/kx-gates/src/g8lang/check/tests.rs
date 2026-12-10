//! Tests of `g8 lang`'s check pass: which layout the keyboard's keys name, and the checks it lags on.

use std::cell::Cell;

use kx_module_api::ports::{KeyChars, Scan};
use windows::Win32::Foundation::RECT;

use super::*;

const EN: LayoutId = LayoutId::new(0x0409_0409);
const FR: LayoutId = LayoutId::new(0x040C_040C);
const AR: LayoutId = LayoutId::new(0x1C01_1C01);

/// Two keys and a key that types nothing in English, as each layout types them.
fn wants() -> Vec<(LayoutId, Vec<CharKey>)> {
    let keys = |q: &str, a: &str, oem: &str| {
        let oem_types = (!oem.is_empty()).then_some(oem);
        vec![
            CharKey::new("c-0x0010", q, Some(q)),
            CharKey::new("c-0x001E", a, Some(a)),
            CharKey::new("c-0x0056", oem, oem_types),
        ]
    };
    vec![
        (EN, keys("q", "a", "")),
        (FR, keys("a", "q", "<")),
        (AR, keys("ض", "ش", "<")),
    ]
}

/// The keyboard's buttons named `names`, in the order of `wants`' keys.
fn read(names: [&str; 3]) -> Vec<KeyRead> {
    let ids = ["c-0x0010", "c-0x001E", "c-0x0056"];
    let key = |(id, name): (&str, &str)| KeyRead {
        id: id.into(),
        name: name.into(),
        rect: RECT::default(),
        invokable: true,
    };
    ids.into_iter().zip(names).map(key).collect()
}

#[test]
fn the_keys_name_the_layout_they_were_drawn_for() {
    let french = read(["a", "q", "<"]);
    assert_eq!(shown(&french, &wants(), FR), Some(FR));
    assert_eq!(shown(&french, &wants(), EN), Some(FR), "behind on French");
    assert_eq!(shown(&read(["ض", "ش", "<"]), &wants(), AR), Some(AR));
}

#[test]
fn a_key_that_types_nothing_in_a_layout_does_not_count_against_it() {
    assert_eq!(shown(&read(["q", "a", "Empty"]), &wants(), EN), Some(EN));
}

#[test]
fn keys_named_for_no_layout_or_not_listed_name_none() {
    assert_eq!(shown(&read(["q", "q", "<"]), &wants(), EN), None, "a mix");
    let mut short = read(["q", "a", ""]);
    short.remove(1);
    assert_eq!(shown(&short, &wants(), EN), None, "a key is not listed");
    assert_eq!(shown(&[], &wants(), EN), None, "nothing read");
}

/// English's two letter keys as the layout table gives them, read with Caps Lock `caps`.
fn english(caps: bool) -> Vec<(LayoutId, Vec<CharKey>)> {
    let letter = |id: &str, base: &str, upper: &str| {
        let chars = KeyChars {
            base: base.into(),
            shift: upper.into(),
            caps: upper.into(),
            caps_shift: base.into(),
            ..KeyChars::default()
        };
        walk::char_key(Scan::new(0), id.into(), &chars, caps)
    };
    let keys = vec![letter("c-0x0010", "q", "Q"), letter("c-0x001E", "a", "A")];
    vec![(EN, keys)]
}

#[test]
fn the_names_are_built_once_in_each_caps_lock_state_before_the_first_check() {
    let calls = Cell::new(0);
    let keys_in = |_: LayoutId, caps: bool| {
        calls.set(calls.get() + 1);
        Ok(english(caps).remove(0).1)
    };
    let built = both(&[EN, FR], keys_in).expect("built");
    assert_eq!(calls.get(), 4, "each layout once in each state");
    let first = |caps| -> Vec<(LayoutId, String)> {
        let names = in_state(&built, caps).iter();
        names.map(|(id, k)| (*id, k[0].base.clone())).collect()
    };
    assert_eq!(first(false), [(EN, "q".to_owned()), (FR, "q".to_owned())]);
    assert_eq!(first(true), [(EN, "Q".to_owned()), (FR, "Q".to_owned())]);
}

#[test]
fn a_layout_whose_names_cannot_be_built_stops_the_pass_before_it_starts() {
    let keys_in = |id: LayoutId, _: bool| {
        if id == FR {
            Err("no table".to_owned())
        } else {
            Ok(Vec::new())
        }
    };
    assert_eq!(both(&[EN, FR], keys_in), Err("no table".to_owned()));
}

#[test]
fn with_caps_lock_on_keys_named_in_capitals_still_name_their_layout() {
    let capitals = read(["Q", "A", ""]);
    assert_eq!(shown(&capitals, &english(true), EN), Some(EN));
    assert_eq!(
        shown(&capitals, &english(false), EN),
        None,
        "read as plain, they would count as behind"
    );
    assert_eq!(shown(&read(["q", "a", ""]), &english(false), EN), Some(EN));
}

#[test]
fn only_checks_whose_keys_named_another_layout_or_none_are_behind() {
    let checks = [
        Checked {
            check: 1,
            want: EN,
            shown: Some(EN),
        },
        Checked {
            check: 2,
            want: FR,
            shown: Some(EN),
        },
        Checked {
            check: 3,
            want: AR,
            shown: None,
        },
    ];
    let lags: Vec<usize> = behind(&checks).iter().map(|c| c.check).collect();
    assert_eq!(lags, [2, 3]);
    assert!(behind(&checks[..1]).is_empty());
}
