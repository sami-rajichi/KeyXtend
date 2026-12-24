//! Where the manifest lies in the file: only the one place Windows itself reads counts, and a damaged or hostile layout
//! is refused.

use super::*;
use proptest::prelude::*;
use std::ops::Range;

/// Where the resources of a made-up program lie, less the zeros that fill its section.
fn held(program: &[u8]) -> Range<usize> {
    let len = program[made::RESOURCES + 4..made::RESOURCES + 8].to_vec();
    let len = u32::from_le_bytes(len.try_into().unwrap());
    made::RAW..made::RAW + usize::try_from(len).unwrap()
}

#[test]
fn a_program_cut_anywhere_before_its_resources_end_is_refused() {
    let whole = with_manifest(OURS);
    let end = held(&whole).end;
    for len in 0..end {
        assert_eq!(
            refused(whole[..len].to_vec()),
            Some(Refusal::Damaged),
            "{len}"
        );
    }
    assert_eq!(refused(whole[..end].to_vec()), None);
}

#[test]
fn a_manifest_that_lies_outside_the_resources_is_refused() {
    assert_eq!(refused(with_manifest("")), Some(Refusal::Damaged), "empty");
    let whole = with_manifest(OURS);
    let leaf = places(&whole, OURS)[0] - 16;
    let len = u32::try_from(OURS.len()).unwrap();
    let at = u32::from_le_bytes(whole[leaf..leaf + 4].try_into().unwrap());
    let over = [
        (at, len + 8),
        (at, u32::MAX),
        (at - 0x1000, len),
        (0, len),
        (u32::MAX, len),
        (u32::MAX, 1),
    ];
    for (place, size) in over {
        let mut program = whole.clone();
        put32(&mut program, leaf, usize::try_from(place).unwrap());
        put32(&mut program, leaf + 4, usize::try_from(size).unwrap());
        assert_eq!(
            refused(program),
            Some(Refusal::Damaged),
            "{place:#x} {size}"
        );
    }
}

#[test]
fn a_manifest_past_what_the_file_gives_its_section_is_refused() {
    let mut program = with_manifest(OURS);
    let given = held(&program).len() - 1;
    put32(&mut program, SIZE, given);
    assert_eq!(refused(program), Some(Refusal::Damaged));
}

/// Where a section's header keeps its size and place in memory, then those in the file.
const MEMORY: usize = made::SECTION + 8;
const RVA: usize = made::SECTION + 12;
const SIZE: usize = made::SECTION + 16;
const PLACE: usize = made::SECTION + 20;

#[test]
fn a_manifest_past_the_memory_of_its_section_is_refused() {
    let mut program = with_manifest(OURS);
    let whole = held(&program).len();
    put32(&mut program, MEMORY, 0);
    assert_eq!(asks(&program), Ok(false), "Windows takes the file's size");
    put32(&mut program, MEMORY, whole - 1);
    assert_eq!(asks(&program), Err(Refusal::Damaged));
    assert_eq!(refused(program), Some(Refusal::Damaged));
}

#[test]
fn a_section_whose_place_in_the_file_windows_would_move_is_refused() {
    let whole = with_manifest(OURS);
    let (head, rest) = whole.split_at(made::RAW);
    for moved in [0x10, 0x100, 0x1FF] {
        let mut program = [head, &vec![0; moved], rest].concat();
        put32(&mut program, PLACE, made::RAW + moved);
        assert_eq!(refused(program), Some(Refusal::Damaged), "{moved:#x}");
    }
    let mut program = whole.clone();
    put32(&mut program, RVA, made::VA - made::RAW);
    put32(&mut program, PLACE, 0);
    put32(&mut program, SIZE, whole.len());
    put32(&mut program, MEMORY, whole.len());
    assert_eq!(refused(program), Some(Refusal::Damaged), "no file place");
}

#[test]
fn a_program_windows_maps_without_its_sections_is_refused() {
    let mut program = with_manifest(OURS);
    put32(&mut program, made::ALIGNMENT, made::RAW);
    assert_eq!(refused(program), Some(Refusal::Damaged));
}

/// `program` with a section before its own whose bytes in the file, but not in memory, reach over it and hold the
/// resources of `decoy` there.
fn covered(program: &[u8], decoy: &[u8]) -> Vec<u8> {
    let before = 0x800;
    let end = program.len();
    let mut b = [program, &vec![0; before], &decoy[made::RAW..]].concat();
    let own = made::SECTION..made::SECTION + made::SECTION_LEN;
    b.copy_within(own.clone(), own.end);
    for (at, v) in [
        (MEMORY, 0x10),
        (RVA, made::VA - before),
        (SIZE, b.len() - end),
        (PLACE, end),
    ] {
        put32(&mut b, at, v);
    }
    made::put16(&mut b, made::SECTIONS, 2);
    b
}

#[test]
fn a_manifest_two_sections_claim_is_refused() {
    let (off, on) = (with_manifest(OURS), with_manifest(ours_on()));
    for (own, decoy) in [(&on, &off), (&off, &on)] {
        let program = covered(own, decoy);
        assert_eq!(asks(&program), Err(Refusal::Damaged));
        assert_eq!(refused(program), Some(Refusal::Damaged));
    }
}

/// A relocation that has Windows add to the eight bytes `at` its page, and one that only fills the table.
const fn wide(at: u16) -> u16 {
    0xA000 | at
}
const FILLER: u16 = 0x0800;

/// Our program with one block of relocations, for the page at memory place `page`, that gives its length as `len`.
fn moving(page: usize, len: usize, moves: &[u16]) -> Vec<u8> {
    let mut b = with_manifest(OURS);
    let at = b.len();
    b.resize(at + 8, 0);
    put32(&mut b, at, page);
    put32(&mut b, at + 4, len);
    b.extend(moves.iter().flat_map(|m| m.to_le_bytes()));
    let (table, held) = (b.len() - at, b.len() - made::RAW);
    for (field, v) in [
        (made::RELOCATIONS, made::VA + at - made::RAW),
        (made::RELOCATIONS + 4, table),
        (MEMORY, held),
        (SIZE, held),
    ] {
        put32(&mut b, field, v);
    }
    b
}

#[test]
fn a_program_whose_manifest_windows_would_change_as_it_maps_it_is_refused() {
    let resources = made::RESOURCES.try_into().unwrap();
    for (page, at, what) in [
        (made::VA, 0x200, "in the manifest"),
        (made::VA, 0x010, "in the folders"),
        (0, 0xFF9, "just before them, reaching in"),
        (0, resources, "in the headers"),
    ] {
        let program = moving(page, 12, &[FILLER, wide(at)]);
        assert_eq!(asks(&program), Err(Refusal::Damaged), "{what}");
        assert_eq!(refused(program), Some(Refusal::Damaged), "{what}");
    }
}

#[test]
fn a_program_whose_relocations_leave_its_manifest_alone_takes_the_switch() {
    let end = u16::try_from(held(&with_manifest(OURS)).len()).unwrap();
    for (page, at) in [(0, 0xFF8), (made::VA, end), (made::VA + 0x1000, 0)] {
        assert_eq!(refused(moving(page, 12, &[FILLER, wide(at)])), None);
    }
}

#[test]
fn a_relocation_table_that_does_not_add_up_is_refused() {
    for len in [0, 7, 11, 13, 14, 0x7FFF_FFFF, 0xFFFF_FFFF] {
        let program = moving(made::VA + 0x1000, len, &[wide(0), 0]);
        assert_eq!(refused(program), Some(Refusal::Damaged), "{len}");
    }
}

#[test]
fn a_resource_folder_windows_would_search_another_way_is_refused() {
    let lang: &[(u32, &[u8])] = &[(ENGLISH, OURS.as_bytes())];
    let own = (MANIFEST, &[(PROGRAM, lang)][..]);
    let mixed = made::program(&[own, (ICON, &[(PROGRAM, lang)])]);
    assert_eq!(refused(mixed), Some(Refusal::Damaged), "out of order");
    let mut named = with_manifest(OURS);
    made::put16(&mut named, made::RAW + 12, 1);
    made::put16(&mut named, made::RAW + 14, 0);
    assert_eq!(
        refused(named),
        Some(Refusal::Damaged),
        "a name that is none"
    );
}

#[test]
fn a_resource_folder_that_leads_back_to_itself_ends() {
    let mut program = with_manifest(OURS);
    let entry = made::RAW + 16;
    put32(&mut program, entry + 4, 0x8000_0000);
    assert_eq!(refused(program), Some(Refusal::NoManifest));
}

/// Values a hostile file could give any field.
const HOSTILE: [usize; 8] = [
    0,
    1,
    0x1F0,
    0xFFFF,
    0x7FFF_FFFF,
    0x8000_0000,
    0xFFFF_FFF0,
    0xFFFF_FFFF,
];

/// Checks that the switch on `program` either refuses it unchanged or turns one ask on and changes nothing else.
fn holds(program: &[u8]) {
    let mut after = program.to_vec();
    let mut want = program.to_vec();
    if turn_on(&mut after).is_ok() {
        let at = (0..program.len()).find(|i| program[*i] != after[*i]);
        let at = at.expect("something changed") - OFF.find('f').unwrap();
        assert_eq!(&program[at..at + OFF.len()], OFF.as_bytes());
        want[at..at + ON.len()].copy_from_slice(ON.as_bytes());
    }
    assert!(after == want, "nothing else changed");
}

#[test]
fn every_field_with_a_hostile_value_is_refused_or_switches_cleanly() {
    let whole = with_manifest(OURS);
    let fields = places(&whole, OURS)[0];
    for at in (0..fields).step_by(2) {
        for value in HOSTILE {
            let mut program = whole.clone();
            put32(&mut program, at, value);
            holds(&program);
        }
    }
}

proptest! {
    #[test]
    fn any_bytes_are_refused_without_a_panic(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        holds(&bytes);
    }

    #[test]
    fn any_two_changed_fields_are_refused_or_switch_cleanly(
        a in 0..0x300_usize, b in 0..0x300_usize, x in any::<u32>(), y in any::<u32>()
    ) {
        let mut program = with_manifest(OURS);
        put32(&mut program, a, usize::try_from(x).unwrap());
        put32(&mut program, b, usize::try_from(y).unwrap());
        holds(&program);
    }
}
