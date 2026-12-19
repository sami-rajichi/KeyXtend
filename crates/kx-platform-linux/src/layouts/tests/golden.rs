//! xkbcommon's labels for `us`, `fr` and `ara` against the golden Windows tables, on the keys both layouts share.

use super::super::key_chars;
use crate::keycodes::KEYCODES;
use crate::keymap::compile;
use crate::keymap::tests::defaults;
use kx_module_api::ports::Slot;
use kx_platform_fake::LayoutFile;
use std::ops::RangeInclusive;

/// The letter rows of a 102-key board: Q to the brackets, A to the quote, Z to the slash.
const LETTER_ROWS: [RangeInclusive<u16>; 3] = [0x10..=0x1B, 0x1E..=0x28, 0x2C..=0x35];

/// One comparison: xkbcommon's `layout` against the golden table `golden`, on `slots` of the keys `on` keeps.
struct Case {
    layout: &'static str,
    golden: &'static str,
    slots: &'static [Slot],
    on: fn(u16) -> bool,
}

/// Each difference between xkbcommon's labels and the golden table on the case's keys and slots, as text.
fn differences(case: &Case) -> Vec<String> {
    let map = compile(&defaults(case.layout, "")).unwrap();
    let file = LayoutFile::golden(case.golden).unwrap();
    let codes = KEYCODES.as_ref().unwrap();
    let keys = file.keys.iter().filter(|(s, _)| (case.on)(s.code()));
    let mut out = Vec::new();
    for (&scan, want) in keys {
        let got = key_chars(&map, codes.x11(scan), 0);
        for &slot in case.slots {
            let same = want.get(slot) == got.get(slot) && want.is_dead(slot) == got.is_dead(slot);
            if !same {
                out.push(format!(
                    "{} {scan} {slot:?}: {:?} / {:?}",
                    case.layout,
                    want.get(slot),
                    got.get(slot)
                ));
            }
        }
    }
    out
}

/// True on a letter-row key.
fn letter_row(code: u16) -> bool {
    LETTER_ROWS.iter().any(|r| r.contains(&code))
}

#[test]
fn us_matches_on_every_key_but_the_iso_one() {
    // The ISO key: Windows' US table repeats the backslash there, xkeyboard-config's pc105 types < and >.
    let slots = &[Slot::Base, Slot::Shift, Slot::Caps, Slot::CapsShift];
    let case = Case {
        layout: "us",
        golden: "en-us",
        slots,
        on: |c| c != 0x56,
    };
    assert_eq!(differences(&case), Vec::<String>::new());
    let altgr = Case {
        layout: "us",
        golden: "en-us",
        slots: &[Slot::AltGr],
        on: |c| c != 0x56,
    };
    assert_eq!(
        differences(&altgr),
        Vec::<String>::new(),
        "US has no third level"
    );
}

#[test]
fn fr_matches_base_and_shift_and_caps_on_the_letters() {
    // The ² key: xkeyboard-config adds ~ on Shift, where Windows has nothing.
    let slots = &[Slot::Base, Slot::Shift];
    let case = Case {
        layout: "fr",
        golden: "fr-fr",
        slots,
        on: |c| c != 0x29,
    };
    assert_eq!(differences(&case), Vec::<String>::new());
    // Windows' Caps Lock also shifts the digit row and punctuation; xkeyboard-config's shifts letters only.
    let letters = |c| letter_row(c) && !matches!(c, 0x1A | 0x1B | 0x28 | 0x32..=0x35);
    let caps = Case {
        layout: "fr",
        golden: "fr-fr",
        slots: &[Slot::Caps, Slot::CapsShift],
        on: letters,
    };
    assert_eq!(differences(&caps), Vec::<String>::new());
}

#[test]
fn ara_matches_the_arabic_letters_base_level_and_spells_lam_alef_as_windows_does() {
    // xkeyboard-config gives the lam-alef key one presentation form, which the table spells as Windows' lam then alef.
    let case = Case {
        layout: "ara",
        golden: "ar-tn",
        slots: &[Slot::Base],
        on: letter_row,
    };
    assert_eq!(differences(&case), Vec::<String>::new());
}
