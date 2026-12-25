//! The build scripts' resource file: it lists every picture of each icon under its group, holds the version facts as
//! Windows reads them, and refuses a cut icon or a version it cannot write. The maker's name has its one place there.
#![allow(clippy::unwrap_used, reason = "a picture too large fails the test")]

#[allow(dead_code, reason = "Only the build scripts link.")]
#[path = "../build/facts.rs"]
mod facts;
#[path = "../build/res.rs"]
mod res;

use res::{Entry, Facts, ICON, ICON_GROUP, VERSION};
use std::path::Path;

/// The repository's folder, from this package's.
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
/// The programs built with these resources.
const PROGRAMS: [&str; 3] = ["keyxtend", "keyxtend-worker", "keyxtend-setup"];
/// Bytes of a `.res` entry's head, which the empty first one is.
const HEAD: usize = 32;

/// Facts with each text its own.
fn facts() -> Facts<'static> {
    Facts {
        product: "Product",
        about: "About it",
        maker: "Maker",
        copyright: "Copyright line",
        version: "1.2.3-beta.4",
        program: "program",
    }
}

/// An `.ico` file of `pictures`, each its side and bytes.
fn ico(pictures: &[(u8, &[u8])]) -> Vec<u8> {
    let count = u16::try_from(pictures.len()).unwrap();
    let mut out = [[0, 0, 1, 0], [0; 4]].concat();
    out.truncate(6);
    out[4..].copy_from_slice(&count.to_le_bytes());
    let mut at = u32::try_from(6 + 16 * pictures.len()).unwrap();
    for (side, bytes) in pictures {
        let len = u32::try_from(bytes.len()).unwrap();
        out.extend([*side, *side, 0, 0, 1, 0, 32, 0]);
        out.extend(len.to_le_bytes());
        out.extend(at.to_le_bytes());
        at += len;
    }
    for (_, bytes) in pictures {
        out.extend(*bytes);
    }
    out
}

/// `text` as Windows holds it in a version block, with its end.
fn wide(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().chain([0]);
    units.flat_map(u16::to_le_bytes).collect()
}

/// True when `part` is somewhere in `bytes`.
fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|w| w == part)
}

#[test]
fn each_icon_gets_its_group_in_order_and_its_pictures_their_own_ids() {
    let icos = [
        ico(&[(16, b"small"), (32, b"larger")]),
        ico(&[(16, b"gear")]),
    ];
    let all = res::entries(&icos, &facts()).expect("the resources are made");
    let of = |kind| all.iter().filter(move |e| e.kind == kind);
    let pictures: Vec<(u16, &[u8])> = of(ICON).map(|e| (e.id, e.data.as_slice())).collect();
    assert_eq!(pictures, [(1, &b"small"[..]), (2, b"larger"), (3, b"gear")]);
    let groups: Vec<(u16, &[u8])> = of(ICON_GROUP).map(|e| (e.id, e.data.as_slice())).collect();
    let row = |side, len, id| [side, side, 0, 0, 1, 0, 32, 0, len, 0, 0, 0, id, 0];
    let first = [&[0, 0, 1, 0, 2, 0][..], &row(16, 5, 1), &row(32, 6, 2)].concat();
    let second = [&[0, 0, 1, 0, 1, 0][..], &row(16, 4, 3)].concat();
    assert_eq!(groups, [(1, first.as_slice()), (2, second.as_slice())]);
}

#[test]
fn the_version_facts_hold_every_text_and_the_numbers() {
    let all = res::entries(&[], &facts()).expect("the resources are made");
    let [Entry { kind, id, data }] = all.as_slice() else {
        panic!("one resource: {all:?}");
    };
    assert_eq!((*kind, *id), (VERSION, 1));
    assert_eq!(
        usize::from(data[0]) + (usize::from(data[1]) << 8),
        data.len()
    );
    let texts = [
        "VS_VERSION_INFO",
        "StringFileInfo",
        "040904B0",
        "CompanyName",
        "Maker",
        "FileDescription",
        "About it",
        "FileVersion",
        "1.2.3-beta.4",
        "LegalCopyright",
        "Copyright line",
        "OriginalFilename",
        "program.exe",
        "ProductName",
        "Product",
        "VarFileInfo",
        "Translation",
    ];
    for text in texts {
        assert!(holds(data, &wide(text)), "{text}");
    }
    let numbers = [2, 0, 1, 0, 0, 0, 3, 0];
    assert!(
        holds(data, &[numbers, numbers].concat()),
        "file and product"
    );
}

#[test]
fn the_file_starts_with_the_empty_entry_and_puts_each_resource_on_a_word() {
    let entry = |kind, data: &[u8]| Entry {
        kind,
        id: 7,
        data: data.to_vec(),
    };
    let file = res::file(&[entry(ICON, b"abcde"), entry(VERSION, b"xy")]).expect("the file");
    let empty = [
        &[0, 0, 0, 0, 32, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0][..],
        &[0; 16],
    ]
    .concat();
    assert_eq!(file[..HEAD], empty);
    assert_eq!(
        file[HEAD..HEAD + 16],
        [5, 0, 0, 0, 32, 0, 0, 0, 255, 255, 3, 0, 255, 255, 7, 0]
    );
    assert_eq!(&file[2 * HEAD..2 * HEAD + 8], b"abcde\0\0\0");
    assert_eq!(&file[3 * HEAD + 8..], b"xy\0\0");
}

#[test]
fn a_cut_icon_and_an_odd_version_are_refused() {
    let mut cut = ico(&[(16, b"picture")]);
    cut.pop();
    assert!(res::entries(&[cut], &facts()).is_err(), "a cut picture");
    assert!(
        res::entries(&[vec![0, 0, 1]], &facts()).is_err(),
        "a cut head"
    );
    for version in ["1.2", "1.2.3.4", "1.2.x", "1.2.70000"] {
        let facts = Facts { version, ..facts() };
        assert!(res::entries(&[], &facts).is_err(), "{version}");
    }
}

#[test]
fn the_root_manifest_names_each_programs_facts_and_icons() {
    let root = Path::new(ROOT);
    for program in PROGRAMS {
        let made = facts::made(root, program, "1.2.3").expect(program);
        assert!(made.from.iter().all(|f| f.is_file()), "{:?}", made.from);
        let version = made.entries.last().expect("the version facts");
        assert!(holds(&version.data, &wide(&format!("{program}.exe"))));
    }
    assert!(facts::made(root, "no-such-program", "1.2.3").is_err());
    assert!(facts::made(&root.join("assets"), PROGRAMS[0], "1.2.3").is_err());
}

/// The About page tells the name that every program's facts hold.
#[test]
fn the_maker_is_the_root_manifests_and_a_manifest_without_one_is_refused() {
    let read = |text: &str| toml::from_str::<toml::Value>(text).unwrap();
    let root = read(include_str!("../../../Cargo.toml"));
    assert_eq!(facts::fact(&root, "maker"), Ok("Sami Rajichi"));
    assert_eq!(env!("KX_MAKER"), "Sami Rajichi");
    for text in ["", "[workspace.metadata.programs]\nmaker = 1"] {
        assert!(facts::fact(&read(text), "maker").is_err(), "{text}");
    }
}

/// The About page's button and the software centres' file take the same page.
#[test]
fn the_page_for_problems_is_the_root_manifests() {
    let read = |text: &str| toml::from_str::<toml::Value>(text).unwrap();
    let root = read(include_str!("../../../Cargo.toml"));
    assert_eq!(facts::fact(&root, "problems"), Ok("issues"));
    assert_eq!(env!("KX_PROBLEMS"), "issues");
    assert!(facts::fact(&read(""), "problems").is_err());
}

/// The copyright line is LICENSE's line that starts with the root manifest's word, which winget's listing reads too.
#[test]
fn the_copyright_line_starts_with_the_root_manifests_word() {
    let read = |text: &str| toml::from_str::<toml::Value>(text).unwrap();
    let root = read(include_str!("../../../Cargo.toml"));
    let licence = include_str!("../../../LICENSE");
    let line = facts::copyright(&root, licence).unwrap();
    assert!(line.starts_with("Copyright"), "{line}");
    assert!(licence.lines().any(|l| l == line));
    let other = read("[workspace.metadata.programs]\ncopyright = \"©\"");
    for manifest in [other, read("")] {
        assert!(facts::copyright(&manifest, licence).is_err());
    }
}
