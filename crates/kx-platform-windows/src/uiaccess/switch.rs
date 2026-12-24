//! Turns uiAccess on in a finished program of ours, just before it is signed (ADR-0108): its manifest's
//! `uiAccess="false"` becomes `"true"` in place. The file is outside data, so any program but ours is refused and left as
//! it was. `cargo xtask` includes this file by its path, so one switch serves every installer.

use super::pe::{Image, Part, u16_at, u32_at};
use std::fmt;
use std::ops::Range;

/// The manifest our build links into the program (`apps/keyxtend/build.rs`), in the bytes MSVC's linker writes back.
/// A program must hold it byte for byte, so nothing Windows would read another way passes.
pub const OURS: &str = include_str!("keyxtend.manifest");
/// What only a program that pins the folders it loads from holds; its log says it too.
pub const PINS: &str = "only-own-folder-and-system32";

/// The manifest's one answer, and as it stands once on; the space keeps the length, so nothing moves.
const ASKS_NOT: &str = r#"uiAccess="false""#;
const ASKS: &str = r#"uiAccess="true" "#;
const _: () = assert!(ASKS.len() == ASKS_NOT.len());

/// The data directories of a program's resources and of its signature.
const RESOURCES: usize = 2;
const SIGNATURE: usize = 4;
/// A manifest's resource type, and the id of a program's own, the only one Windows reads at its start.
const MANIFEST: u32 = 24;
const PROGRAM: u32 = 1;
/// A resource folder's length and its counts of named and numbered entries; an entry's length and its target's place.
const FOLDER_LEN: usize = 16;
const NAMED_AT: usize = 12;
const NUMBERED_AT: usize = 14;
const ENTRY_LEN: usize = 8;
const TO_AT: usize = 4;
/// The mark of an entry that leads to a folder, not to a resource.
const FOLDER: u32 = 0x8000_0000;

/// Why a program was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// It is no whole Windows program, or Windows could map its manifest another way than the file holds it.
    Damaged,
    /// It is signed, and a change would break its signature.
    Signed,
    /// It holds no manifest that Windows would read.
    NoManifest,
    /// It holds more than one manifest.
    ManyManifests,
    /// Its manifest is not the one our build links in.
    Foreign,
    /// It asks for uiAccess already.
    On,
    /// It does not pin the folders it loads from.
    Unpinned,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Damaged => "it is not a whole Windows program as our linker writes it",
            Self::Signed => "it is signed already",
            Self::NoManifest => "it holds no manifest",
            Self::ManyManifests => "it holds more than one manifest",
            Self::Foreign => "its manifest is not the one our build links in",
            Self::On => "it asks for uiAccess already",
            Self::Unpinned => "it does not pin the folders it loads from",
        })
    }
}

impl std::error::Error for Refusal {}

/// Whether the program `exe` asks for uiAccess, signed or not.
///
/// # Errors
/// Why it cannot be told.
pub fn asks(exe: &[u8]) -> Result<bool, Refusal> {
    let image = Image::read(exe).ok_or(Refusal::Damaged)?;
    ask(exe, manifest(exe, &image)?).map(|(_, on)| on)
}

/// The one manifest of the program `exe`, whoever's it is, as the file holds it: the stage reads the setup helper's.
///
/// # Errors
/// Why it cannot be read.
pub fn manifest_of(exe: &[u8]) -> Result<&[u8], Refusal> {
    let image = Image::read(exe).ok_or(Refusal::Damaged)?;
    exe.get(manifest(exe, &image)?).ok_or(Refusal::Damaged)
}

/// Turns uiAccess on in the unsigned program `exe`, which must pin its folders and not ask yet. Only that answer
/// changes, in the same length.
///
/// # Errors
/// Why it was refused; `exe` is then as it was.
pub fn turn_on(exe: &mut [u8]) -> Result<(), Refusal> {
    let image = Image::read(exe).ok_or(Refusal::Damaged)?;
    if image.part(SIGNATURE).ok_or(Refusal::Damaged)? != Part::default() {
        return Err(Refusal::Signed);
    }
    let (at, on) = ask(exe, manifest(exe, &image)?)?;
    if on {
        return Err(Refusal::On);
    }
    if !exe.windows(PINS.len()).any(|w| w == PINS.as_bytes()) {
        return Err(Refusal::Unpinned);
    }
    let text = exe.get_mut(at..at + ASKS_NOT.len());
    text.ok_or(Refusal::Damaged)?
        .copy_from_slice(ASKS.as_bytes());
    Ok(())
}

/// Where the one manifest of the program `exe`, read as `image`, lies: in its resources by type, id and language,
/// three folders deep, so no resource that leads back to another can hold the search.
fn manifest(exe: &[u8], image: &Image<'_>) -> Result<Range<usize>, Refusal> {
    let part = image.part(RESOURCES).ok_or(Refusal::Damaged)?;
    if part.at == 0 {
        return Err(Refusal::NoManifest);
    }
    let held = image.span(part).ok_or(Refusal::Damaged)?;
    image.still(part).ok_or(Refusal::Damaged)?;
    let tree = exe.get(held.clone()).ok_or(Refusal::Damaged)?;
    let mut types = entries(tree, 0)?;
    types.retain(|e| e.id == MANIFEST);
    let own = only(&entries(tree, only(&types)?.folder()?)?)?;
    if own.id != PROGRAM {
        return Err(Refusal::NoManifest);
    }
    let leaf = only(&entries(tree, own.folder()?)?)?.leaf()?;
    let place = Part {
        at: u32_at(tree, leaf).ok_or(Refusal::Damaged)?,
        len: u32_at(tree, leaf.saturating_add(size_of::<u32>())).ok_or(Refusal::Damaged)?,
    };
    let text = image.span(place).ok_or(Refusal::Damaged)?;
    let inside = held.start <= text.start && text.end <= held.end;
    inside.then_some(text).ok_or(Refusal::Damaged)
}

/// An entry of a resource folder: its number, or the mark and place of its name, and where it leads.
#[derive(Debug, Clone, Copy)]
struct Entry {
    id: u32,
    to: u32,
}

impl Entry {
    /// The place of the folder it leads to.
    fn folder(self) -> Result<usize, Refusal> {
        let at = self.to.checked_sub(FOLDER).ok_or(Refusal::Damaged)?;
        usize::try_from(at).map_err(|_| Refusal::Damaged)
    }

    /// The place of the resource it leads to.
    fn leaf(self) -> Result<usize, Refusal> {
        let at = Some(self.to).filter(|to| *to < FOLDER);
        let at = at.ok_or(Refusal::Damaged)?;
        usize::try_from(at).map_err(|_| Refusal::Damaged)
    }
}

/// The entries of the folder at `at` in the resources `tree`, the named ones first; `tree` holds each, so a false count
/// is refused, and so are numbers out of order, among which Windows could find another one.
fn entries(tree: &[u8], at: usize) -> Result<Vec<Entry>, Refusal> {
    let (split, list) = listed(tree, at).ok_or(Refusal::Damaged)?;
    let entry = |e: &[u8; ENTRY_LEN]| {
        Some(Entry {
            id: u32_at(e, 0)?,
            to: u32_at(e, TO_AT)?,
        })
    };
    let found: Vec<Entry> = list.as_chunks().0.iter().filter_map(entry).collect();
    let (names, numbers) = found.split_at_checked(split).ok_or(Refusal::Damaged)?;
    let plain = names.iter().all(|e| e.id >= FOLDER)
        && numbers.iter().all(|e| e.id < FOLDER)
        && numbers.is_sorted_by_key(|e| e.id);
    plain.then_some(found).ok_or(Refusal::Damaged)
}

/// How many entries of the folder at `at` in `tree` are named, and the bytes of them all.
fn listed(tree: &[u8], at: usize) -> Option<(usize, &[u8])> {
    let folder = tree.get(at..)?;
    let named = usize::from(u16_at(folder, NAMED_AT)?);
    let count = named + usize::from(u16_at(folder, NUMBERED_AT)?);
    let list = folder.get(FOLDER_LEN..FOLDER_LEN + count * ENTRY_LEN)?;
    Some((named, list))
}

/// The one entry in `found`.
fn only(found: &[Entry]) -> Result<Entry, Refusal> {
    match found {
        [] => Err(Refusal::NoManifest),
        [one] => Ok(*one),
        _ => Err(Refusal::ManyManifests),
    }
}

/// Where our manifest at `place` in `exe` says whether it asks for uiAccess, and its answer.
fn ask(exe: &[u8], place: Range<usize>) -> Result<(usize, bool), Refusal> {
    let start = place.start;
    let text = exe.get(place).ok_or(Refusal::Damaged)?;
    let at = OURS.find(ASKS_NOT).ok_or(Refusal::Foreign)?;
    if text == OURS.as_bytes() {
        Ok((start + at, false))
    } else if text == OURS.replacen(ASKS_NOT, ASKS, 1).as_bytes() {
        Ok((start + at, true))
    } else {
        Err(Refusal::Foreign)
    }
}
