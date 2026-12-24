//! The resources a built Windows program holds (its manifest, icons and version facts), and the libraries it imports,
//! read from its file without running it.

use image::{Image, Part, u16_at, u32_at};

/// The Windows adapter's own reader of a program's headers, taken in by its path, as no test tool depends on an adapter.
#[allow(
    dead_code,
    reason = "A program's resources need only a part of it."
)]
#[path = "../../kx-platform-windows/src/uiaccess/pe.rs"]
#[rustfmt::skip]
mod image;

/// The data directory of a program's resources.
const RESOURCES: usize = 2;
/// A resource folder's head with its two counts (named, then numbered), an entry, and the bit that marks a name in
/// place of a number, and a folder in place of a resource.
const FOLDER_LEN: usize = 16;
const COUNTS_AT: [usize; 2] = [12, 14];
const ENTRY_LEN: usize = 8;
const HIGH_BIT: u32 = 0x8000_0000;
/// The import table and the delay-load table: each one's data directory, descriptor length and where a descriptor
/// names its library.
const IMPORTS: (usize, usize, usize) = (1, 20, 12);
const DELAYED: (usize, usize, usize) = (13, 32, 4);

/// The libraries a program imports, lower case: those Windows loads before it starts, and those it loads at a first call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imports {
    /// Loaded before the program starts.
    pub now: Vec<String>,
    /// Delay-loaded.
    pub later: Vec<String>,
}

/// One resource: its type and id, 0 for a named one, its language and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    /// The type's number.
    pub kind: usize,
    /// The resource's number.
    pub id: usize,
    /// The language's number.
    pub lang: usize,
    /// What it holds.
    pub data: Vec<u8>,
}

/// Every resource of the program `exe`, in the file's order; `None` when it does not read as one.
#[must_use]
pub fn resources(exe: &[u8]) -> Option<Vec<Resource>> {
    let image = Image::read(exe)?;
    let tree = exe.get(image.span(image.part(RESOURCES)?)?)?;
    let mut out = Vec::new();
    for (kind, ids) in folder(tree, 0)? {
        for (id, langs) in folder(tree, ids)? {
            for (lang, leaf) in folder(tree, langs)? {
                let data = Part {
                    at: u32_at(tree, leaf)?,
                    len: u32_at(tree, leaf + size_of::<u32>())?,
                };
                out.push(Resource {
                    kind,
                    id,
                    lang,
                    data: exe.get(image.span(data)?)?.to_vec(),
                });
            }
        }
    }
    Some(out)
}

/// The libraries the program `exe` imports; `None` when it does not read as one.
#[must_use]
pub fn imports(exe: &[u8]) -> Option<Imports> {
    let image = Image::read(exe)?;
    let (now, later) = (names(exe, &image, IMPORTS)?, names(exe, &image, DELAYED)?);
    Some(Imports { now, later })
}

/// The library names that the table `(dir, len, name_at)` of `image` lists; none when it has no such table.
fn names(
    exe: &[u8],
    image: &Image,
    (dir, len, name_at): (usize, usize, usize),
) -> Option<Vec<String>> {
    let part = image.part(dir)?;
    if part.at == 0 {
        return Some(Vec::new());
    }
    let (mut at, mut out) = (image.place(part.at)?, Vec::new());
    while exe.get(at..at.checked_add(len)?)?.iter().any(|b| *b != 0) {
        let text = exe.get(image.place(u32_at(exe, at + name_at)?)?..)?;
        let end = text.iter().position(|b| *b == 0)?;
        out.push(String::from_utf8_lossy(&text[..end]).to_lowercase());
        at += len;
    }
    Some(out)
}

/// The entries of the folder at `at` of `tree`: each one's number, 0 for a named one, and where it leads.
fn folder(tree: &[u8], at: usize) -> Option<Vec<(usize, usize)>> {
    let [named, numbered] = COUNTS_AT.map(|c| u16_at(tree, at + c).map(usize::from));
    let entry = |i: usize| {
        let entry = at + FOLDER_LEN + i * ENTRY_LEN;
        let (number, to) = (
            u32_at(tree, entry)?,
            u32_at(tree, entry + size_of::<u32>())?,
        );
        let number = if number & HIGH_BIT == 0 { number } else { 0 };
        let (number, to) = (number.try_into().ok()?, (to & !HIGH_BIT).try_into().ok()?);
        Some((number, to))
    };
    (0..named? + numbered?).map(entry).collect()
}
