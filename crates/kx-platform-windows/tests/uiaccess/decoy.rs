//! Programs that Windows reads another way than a simple reader would: manifests whose text misleads, a file with two
//! places for its resources, and one whose relocations change its manifest as Windows maps it.

use super::{OFF, ON, OURS};
use std::path::Path;

/// The manifest's element, which holds the one answer Windows reads, and the end of the root's tag.
const LEVEL: &str = r#"<asmv3:requestedExecutionLevel level="asInvoker" uiAccess="false">"#;
const ROOT: &str = r#" manifestVersion="1.0">"#;

/// `text` in UTF-16 without a mark of it.
fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// Our manifest with `hidden` at its start and no level of its own.
fn hiding(hidden: &str) -> Vec<u8> {
    let (before, rest) = OURS.split_once("<asmv3:trustInfo>").unwrap();
    let (_, after) = rest.split_once("</asmv3:trustInfo>").unwrap();
    let before = before.replace(ROOT, &format!("{ROOT}{hidden}"));
    [before, after.to_owned()].concat().into_bytes()
}

/// Manifests that hold our element's text, each by a name, with the uiAccess Windows reads; none where it refuses them.
pub fn forms() -> Vec<(&'static str, Vec<u8>, Option<u32>)> {
    let asks = OURS.replace(OFF, ON).replace("UTF-8\" s", "UTF-16\" s");
    let asks = asks.trim_start_matches('\u{FEFF}');
    let (decl, rest) = asks.split_at(asks.find("<assembly").unwrap());
    // An even count of bytes, so the marks after them stay whole.
    let text = format!("{LEVEL}{}", " ".repeat(LEVEL.len() % 2));
    let utf16 = [
        wide("\u{FEFF}"),
        wide(decl),
        wide("<!--"),
        text.into_bytes(),
        wide("-->"),
        wide(rest),
    ];
    let v3 = r#"xmlns:asmv3="urn:schemas-microsoft-com:asm.v3""#;
    vec![
        ("utf16", utf16.concat(), Some(1)),
        ("instruction", hiding(&format!("<?x {LEVEL} ?>")), Some(0)),
        ("quoted", hiding(&format!("<y x='{LEVEL}'/>")), None),
        (
            "namespace",
            OURS.replace(v3, r#"xmlns:asmv3="urn:another""#)
                .into_bytes(),
            Some(0),
        ),
    ]
}

/// The header's places: of itself, its count of sections, the length of what follows, and the first section's header,
/// whose name, memory size, memory place, file size and file place these are.
const PE_AT: usize = 0x3C;
const SECTIONS: usize = 6;
const OPTIONAL_LEN: usize = 20;
const OPTIONAL: usize = 24;
const SECTION_LEN: usize = 40;
const RVA: usize = 12;
const SIZE: usize = 16;
const PLACE: usize = 20;
/// What a section's place in the file is a multiple of.
const SECTOR: usize = 512;
const RESOURCES: &[u8] = b".rsrc\0\0\0";
const RELOCATIONS: &[u8] = b".reloc\0\0";
/// A page of memory, and a relocation that has Windows add the program's shift to eight bytes of it.
const PAGE: usize = 0x1000;
const WIDE: usize = 0xA000;
/// Where what follows the header keeps the relocations' length.
const RELOCATIONS_LEN: usize = 112 + 5 * 8 + 4;

/// The number of four bytes at `at`.
fn get(b: &[u8], at: usize) -> usize {
    usize::try_from(u32::from_le_bytes(b[at..at + 4].try_into().unwrap())).unwrap()
}

/// Writes `v` at `at`.
fn put(b: &mut [u8], at: usize, v: usize) {
    b[at..at + 4].copy_from_slice(&u32::try_from(v).unwrap().to_le_bytes());
}

/// The header of the section `name` in the program `b`.
fn section(b: &[u8], name: &[u8]) -> usize {
    let pe = get(b, PE_AT);
    let first = pe + OPTIONAL + (get(b, pe + OPTIONAL_LEN) & 0xFFFF);
    let count = get(b, pe + SECTIONS) & 0xFFFF;
    let mut heads = (0..count).map(|i| first + i * SECTION_LEN);
    heads.find(|at| b[*at..].starts_with(name)).unwrap()
}

/// The bytes the file `b` gives the section whose header is at `head`.
fn held(b: &[u8], head: usize) -> &[u8] {
    &b[get(b, head + PLACE)..][..get(b, head + SIZE)]
}

/// Writes to `path` the program `own` whose section before the resources moves to the file's end and grows there, over
/// the resources' place in memory, with those of `other`. Windows maps a section no further than its memory size.
pub fn cover(own: &Path, other: &Path, path: &Path) {
    let (mut b, other) = (std::fs::read(own).unwrap(), std::fs::read(other).unwrap());
    let head = section(&b, RESOURCES);
    let before = head - SECTION_LEN;
    let gap = get(&b, head + RVA) - get(&b, before + RVA);
    let mut grown = held(&b, before).to_vec();
    grown.resize(gap, 0);
    grown.extend_from_slice(held(&other, section(&other, RESOURCES)));
    b.resize(b.len().next_multiple_of(SECTOR), 0);
    let at = b.len();
    b.append(&mut grown);
    let size = b.len() - at;
    put(&mut b, before + PLACE, at);
    put(&mut b, before + SIZE, size);
    std::fs::write(path, b).unwrap();
}

/// Writes to `path` the program `own` whose last block of relocations changes the start of its manifest's text instead;
/// Windows takes the blocks in the order of their pages.
pub fn move_manifest(own: &Path, path: &Path) {
    let mut b = std::fs::read(own).unwrap();
    let (held_by, table) = (section(&b, RESOURCES), section(&b, RELOCATIONS));
    // The program's own manifest is written last, after the icons that hold its bytes.
    let text = b.windows(OURS.len()).rposition(|w| w == OURS.as_bytes());
    let at = text.unwrap() - get(&b, held_by + PLACE) + get(&b, held_by + RVA);
    let (start, pe) = (get(&b, table + PLACE), get(&b, PE_AT));
    let end = start + get(&b, pe + OPTIONAL + RELOCATIONS_LEN);
    let next = |block: &usize| Some(block + get(&b, block + 4)).filter(|next| *next < end);
    let block = std::iter::successors(Some(start), next).last().unwrap();
    let len = get(&b, block + 4);
    b[block + 8..block + len].fill(0);
    put(&mut b, block, at - at % PAGE);
    put(&mut b, block + 8, WIDE | (at % PAGE));
    std::fs::write(path, b).unwrap();
}
