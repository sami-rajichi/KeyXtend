//! The switch on made-up programs: only our own manifest's one answer changes, and any other program is refused
//! unchanged, by its manifest (`forms`) or how its file is laid out (`layout`). `tests/uiaccess.rs` asks Windows.

use super::switch::{self, OURS, PINS, Refusal, asks, manifest_of, turn_on};
use made::{ENGLISH, MANIFEST, PROGRAM, put32, with_manifest};

mod forms;
mod layout;
pub(crate) mod made;

const OFF: &str = r#"uiAccess="false""#;
const ON: &str = r#"uiAccess="true" "#;
/// Resource types beside a manifest: an icon's picture below its type's number, a group of them and a version block.
const ICON: u32 = 3;
const ICON_GROUP: u32 = 14;
const VERSION: u32 = 16;
/// Another language.
const FRENCH: u32 = 1036;

/// Our manifest once it asks for uiAccess.
fn ours_on() -> String {
    OURS.replace(OFF, ON)
}

/// Where `text` stands in `bytes`.
fn places(bytes: &[u8], text: &str) -> Vec<usize> {
    let found = bytes.windows(text.len()).enumerate();
    found
        .filter(|(_, w)| *w == text.as_bytes())
        .map(|(at, _)| at)
        .collect()
}

/// The refusal of `program`, checked to leave it unchanged.
fn refused(mut program: Vec<u8>) -> Option<Refusal> {
    let before = program.clone();
    let why = turn_on(&mut program).err();
    if why.is_some() {
        assert!(program == before, "a refusal changes nothing");
    }
    why
}

#[test]
fn only_the_manifests_own_ask_changes() {
    let mut program = with_manifest(OURS);
    let before = program.clone();
    assert_eq!(asks(&program), Ok(false));
    assert_eq!(turn_on(&mut program), Ok(()));
    assert_eq!(asks(&program), Ok(true));
    let at = places(&before, OFF)[0];
    let mut want = before;
    want[at..at + ON.len()].copy_from_slice(ON.as_bytes());
    assert!(program == want, "one attribute changed, in the same length");
}

#[test]
fn the_manifest_is_found_by_its_type_beside_icons_that_hold_the_same_text() {
    let picture: &[(u32, &[u8])] = &[(ENGLISH, OURS.as_bytes())];
    let mut program = made::program(&[
        (ICON, &[(1, picture), (2, picture)]),
        (ICON_GROUP, &[(PROGRAM, picture)]),
        (VERSION, &[(PROGRAM, picture)]),
        (MANIFEST, &[(PROGRAM, &[(ENGLISH, OURS.as_bytes())])]),
        (MANIFEST + 1, &[(PROGRAM, picture)]),
    ]);
    program.extend_from_slice(OURS.as_bytes());
    let before = places(&program, OFF);
    assert_eq!((before.len(), turn_on(&mut program)), (7, Ok(())));
    assert_eq!(places(&program, ON), [before[4]]);
    assert_eq!(places(&program, OFF).len(), 6);
}

#[test]
fn a_program_without_its_own_manifest_is_refused() {
    let lang: &[(u32, &[u8])] = &[(ENGLISH, OURS.as_bytes())];
    let none: Option<Refusal> = Some(Refusal::NoManifest);
    assert_eq!(refused(made::program(&[])), none);
    assert_eq!(refused(made::program(&[(ICON, &[(PROGRAM, lang)])])), none);
    assert_eq!(refused(made::program(&[(MANIFEST, &[])])), none);
    let library = made::program(&[(MANIFEST, &[(2, lang)])]);
    assert_eq!(refused(library), none, "Windows reads a library's id there");
    let mut bare = with_manifest(OURS);
    put32(&mut bare, made::RESOURCES, 0);
    assert_eq!(refused(bare), none, "no resources at all");
}

#[test]
fn a_program_with_two_manifests_is_refused() {
    let lang: &[(u32, &[u8])] = &[(ENGLISH, OURS.as_bytes())];
    let twice: [made::Types<'_>; 3] = [
        &[(MANIFEST, &[(PROGRAM, lang), (2, lang)])],
        &[(
            MANIFEST,
            &[(PROGRAM, &[lang[0], (FRENCH, OURS.as_bytes())])],
        )],
        &[
            (MANIFEST, &[(PROGRAM, lang)]),
            (MANIFEST, &[(PROGRAM, lang)]),
        ],
    ];
    for types in twice {
        assert_eq!(refused(made::program(types)), Some(Refusal::ManyManifests));
    }
}

#[test]
fn a_program_that_asks_already_is_refused_and_says_so() {
    let program = with_manifest(ours_on());
    assert_eq!(asks(&program), Ok(true));
    assert_eq!(refused(program), Some(Refusal::On));
}

#[test]
fn a_signed_program_is_refused_whatever_it_asks() {
    for (text, on) in [(OURS.to_owned(), false), (ours_on(), true)] {
        for field in [made::SIGNATURE, made::SIGNATURE + 4] {
            let mut program = with_manifest(&text);
            put32(&mut program, field, 8);
            assert_eq!(asks(&program), Ok(on), "a signed one still reads");
            assert_eq!(refused(program), Some(Refusal::Signed));
        }
    }
}

#[test]
fn a_program_that_does_not_pin_its_folders_never_gets_ui_access() {
    let mut program = with_manifest(OURS);
    program[made::PINS_AT] ^= 1;
    assert_eq!(places(&program, PINS), [] as [usize; 0]);
    assert_eq!(asks(&program), Ok(false));
    assert_eq!(refused(program), Some(Refusal::Unpinned));
}

#[test]
fn what_is_no_program_is_refused() {
    let library = [b"\x7fELF".as_slice(), OURS.as_bytes()].concat();
    for bytes in [Vec::new(), b"MZ".to_vec(), vec![0; 4096], library] {
        assert_eq!(refused(bytes), Some(Refusal::Damaged));
    }
}

#[test]
fn any_programs_one_manifest_reads_as_it_is_held() {
    let theirs = r#"<requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>"#;
    assert_eq!(manifest_of(&with_manifest(theirs)), Ok(theirs.as_bytes()));
    assert_eq!(manifest_of(&with_manifest(OURS)), Ok(OURS.as_bytes()));
    assert_eq!(manifest_of(&made::program(&[])), Err(Refusal::NoManifest));
    assert_eq!(manifest_of(b"MZ"), Err(Refusal::Damaged));
}
