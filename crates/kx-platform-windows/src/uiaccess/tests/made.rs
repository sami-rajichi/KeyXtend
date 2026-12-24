//! Made-up Windows programs: the smallest 64-bit image that pins its folders, whose one section holds the given
//! resources.

use super::switch::PINS;

/// Where the parts of a made-up program lie in the file: its directories for resources, for the signature and for the
/// relocations, its section's header, and that section.
pub const RESOURCES: usize = DIRS + 2 * DIR_LEN;
pub const SIGNATURE: usize = DIRS + 4 * DIR_LEN;
pub const RELOCATIONS: usize = DIRS + 5 * DIR_LEN;
pub const SECTION: usize = DIRS + DIR_COUNT * DIR_LEN;
pub const RAW: usize = 0x200;
/// The headers' count of sections, the distance their sections keep in memory, and the mark of a program that pins its
/// folders, after room for a second section's header.
pub const SECTIONS: usize = COFF + 2;
pub const ALIGNMENT: usize = OPTIONAL + 32;
pub const PINS_AT: usize = SECTION + 2 * SECTION_LEN;
pub const SECTION_LEN: usize = 40;
/// Where that section lies in memory.
pub const VA: usize = 0x1000;

/// The resource type of a manifest, the id of a program's own, and American English.
pub const MANIFEST: u32 = 24;
pub const PROGRAM: u32 = 1;
pub const ENGLISH: u32 = 1033;

const PE: usize = 0x40;
const COFF: usize = PE + 4;
const OPTIONAL: usize = COFF + 20;
const DIRS: usize = OPTIONAL + 112;
const DIR_LEN: usize = 8;
const DIR_COUNT: usize = 16;
const FOLDER_LEN: usize = 16;
const ENTRY_LEN: usize = 8;
const LEAF_LEN: usize = 16;
/// The mark of a resource entry that leads to a folder.
const FOLDER: usize = 0x8000_0000;

/// A resource's bytes by language, those by id, and those by type.
pub type Langs<'a> = &'a [(u32, &'a [u8])];
pub type Ids<'a> = &'a [(u32, Langs<'a>)];
pub type Types<'a> = &'a [(u32, Ids<'a>)];

pub fn put16(b: &mut [u8], at: usize, v: usize) {
    b[at..at + 2].copy_from_slice(&u16::try_from(v).unwrap().to_le_bytes());
}

pub fn put32(b: &mut [u8], at: usize, v: usize) {
    b[at..at + 4].copy_from_slice(&u32::try_from(v).unwrap().to_le_bytes());
}

/// A program holding `manifest` as its own and nothing else.
pub fn with_manifest(manifest: impl AsRef<[u8]>) -> Vec<u8> {
    program(&[(MANIFEST, &[(PROGRAM, &[(ENGLISH, manifest.as_ref())])])])
}

/// A program holding the resources `types`.
pub fn program(types: Types<'_>) -> Vec<u8> {
    let langs = |tree: &mut Vec<u8>, langs: Langs<'_>| folder(tree, langs, 0, &leaf);
    let ids = |tree: &mut Vec<u8>, ids: Ids<'_>| folder(tree, ids, FOLDER, &langs);
    let mut tree = Vec::new();
    folder(&mut tree, types, FOLDER, &ids);
    let mut b = headers(tree.len());
    b.append(&mut tree);
    b.resize(b.len().next_multiple_of(RAW), 0);
    b
}

/// The headers of a program whose one section, its resources, is `len` bytes long.
fn headers(len: usize) -> Vec<u8> {
    let mut b = vec![0; RAW];
    b[..2].copy_from_slice(b"MZ");
    b[PE..COFF].copy_from_slice(b"PE\0\0");
    for (at, v) in [
        (SECTIONS, 1),
        (COFF + 16, SECTION - OPTIONAL),
        (OPTIONAL, 0x20b),
    ] {
        put16(&mut b, at, v);
    }
    let places = [
        (0x3C, PE),
        (ALIGNMENT, 0x1000),
        (DIRS - 4, DIR_COUNT),
        (RESOURCES, VA),
        (RESOURCES + 4, len),
        (SECTION + 8, len),
        (SECTION + 12, VA),
        (SECTION + 16, len.next_multiple_of(RAW)),
        (SECTION + 20, RAW),
    ];
    for (at, v) in places {
        put32(&mut b, at, v);
    }
    b[PINS_AT..PINS_AT + PINS.len()].copy_from_slice(PINS.as_bytes());
    b
}

/// Adds a resource folder of `items` to `tree`, each by its id and `mark`ed; `add` adds what an item leads to.
fn folder<T: Copy>(
    tree: &mut Vec<u8>,
    items: &[(u32, T)],
    mark: usize,
    add: &dyn Fn(&mut Vec<u8>, T),
) {
    let at = tree.len();
    tree.resize(at + FOLDER_LEN + items.len() * ENTRY_LEN, 0);
    put16(tree, at + 14, items.len());
    for (i, (id, item)) in items.iter().enumerate() {
        let (entry, to) = (at + FOLDER_LEN + i * ENTRY_LEN, tree.len() | mark);
        put32(tree, entry, usize::try_from(*id).unwrap());
        put32(tree, entry + 4, to);
        add(tree, *item);
    }
}

/// Adds the resource `data` to `tree`: its place and size, then its bytes.
fn leaf(tree: &mut Vec<u8>, data: &[u8]) {
    let at = tree.len();
    tree.resize(at + LEAF_LEN, 0);
    put32(tree, at, VA + at + LEAF_LEN);
    put32(tree, at + 4, data.len());
    tree.extend_from_slice(data);
    tree.resize(tree.len().next_multiple_of(4), 0);
}
