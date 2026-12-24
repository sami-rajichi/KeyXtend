//! The search for the building PC in a shipped file: its folders, also in MSYS form, and its user and PC names, as UTF-8
//! or UTF-16 text, in any letter case and with either separator. Qt's and Microsoft's own files pass, as others built
//! them, and the home folder and the names count only in what the stage builds, as others' texts may hold a look-alike.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::StageError;
use super::check::path_key;
use super::private::Private;
use crate::devtools::{DevError, paths};

/// The most characters of a found text a refusal shows.
const SHOWN: usize = 160;

/// A text of the building PC found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Leak {
    /// The word for what it names.
    pub word: String,
    /// The text, from where it starts.
    pub text: String,
}

/// Fails on the first file in `stage` but `others` that names the building PC; the home folder and the names count only
/// in those `built`. Each file is given by its path in the stage.
pub(crate) fn refuse(
    stage: &Path,
    others: &[PathBuf],
    built: &[PathBuf],
    private: &Private,
) -> Result<(), DevError> {
    let (ours, shared) = (Search::new(private, true), Search::new(private, false));
    let keys = |files: &[PathBuf]| files.iter().map(|f| path_key(f)).collect::<BTreeSet<_>>();
    let (passes, built) = (keys(others), keys(built));
    for file in paths::files(stage)? {
        let key = path_key(&file);
        if passes.contains(&key) {
            continue;
        }
        let search = if built.contains(&key) { &ours } else { &shared };
        if let Some(Leak { word, text }) = search.first(&std::fs::read(stage.join(&file))?) {
            let by = paths::text(&file);
            return Err(StageError::Leak { by, word, text }.into());
        }
    }
    Ok(())
}

/// The bytes in one unit of each text: UTF-8's and UTF-16's.
const WIDTHS: [usize; 2] = [1, 2];
/// What every separator in a text counts as.
const SLASH: char = '/';
const SEP: u32 = SLASH as u32;
/// The other separator.
const BACK: u32 = '\\' as u32;
/// What follows a drive's letter in a Windows path.
const DRIVE: char = ':';
/// The marks a PC's name may hold beside letters and digits.
const NAME_MARKS: [char; 2] = ['-', '_'];

/// One text to find, in one encoding.
struct Needle {
    /// The word for what it names.
    word: String,
    /// The bytes in one unit.
    width: usize,
    /// Its units in lower case, with one `SEP` for each run of separators.
    units: Vec<u32>,
    /// True if it counts only with no letter, digit or name mark on either side.
    whole: bool,
}

/// The texts to find, and the bytes one can start with.
struct Search {
    needles: Vec<Needle>,
    starts: [bool; 256],
}

impl Search {
    /// The search for `private`'s folders, the narrowest first so it gives the word, then its names: the user's as
    /// folder names and the PC's as whole words. Only a search of a file we `built` holds the home and the names.
    fn new(private: &Private, built: bool) -> Self {
        let folders = private
            .folders
            .iter()
            .rev()
            .filter(|f| built || !f.personal);
        let folders = folders.flat_map(|f| {
            let forms = forms(&paths::text(&f.path));
            forms.into_iter().map(|text| (f.word.clone(), text, false))
        });
        let names = private.names.iter().filter(|_| built).map(|n| {
            let text = if n.folder {
                format!("{SLASH}{}{SLASH}", n.text)
            } else {
                n.text.clone()
            };
            (n.word.clone(), text, !n.folder)
        });
        let texts: Vec<(String, String, bool)> = folders.chain(names).collect();
        let in_both = |(word, text, whole): &(String, String, bool)| {
            WIDTHS.map(|width| Needle {
                word: word.clone(),
                width,
                units: units(text, width),
                whole: *whole,
            })
        };
        let needles: Vec<Needle> = texts.iter().flat_map(in_both).collect();
        let mut starts = [false; 256];
        for byte in 0..=u8::MAX {
            let begins = |n: &Needle| {
                n.units
                    .first()
                    .is_some_and(|u| low(*u) == fold(byte.into()))
            };
            starts[usize::from(byte)] = needles.iter().any(begins);
        }
        Self { needles, starts }
    }

    /// The first text found in `bytes`.
    fn first(&self, bytes: &[u8]) -> Option<Leak> {
        let starts = bytes.iter().enumerate();
        let mut places = starts.filter(|(_, b)| self.starts[usize::from(**b)]);
        places.find_map(|(at, _)| {
            let found = self.needles.iter().find(|n| n.is_at(bytes, at))?;
            Some(Leak {
                word: found.word.clone(),
                text: shown(bytes, at, found.width),
            })
        })
    }
}

impl Needle {
    /// True if this text is in `bytes` at `at`, where a run of separators counts as one, and whole where it must be.
    fn is_at(&self, bytes: &[u8], at: usize) -> bool {
        let Some(end) = self.end(bytes, at) else {
            return false;
        };
        let joins = |at: Option<usize>| {
            let unit = at.and_then(|i| unit(bytes, i, self.width));
            unit.and_then(char::from_u32)
                .is_some_and(|c| c.is_alphanumeric() || NAME_MARKS.contains(&c))
        };
        !self.whole || !(joins(at.checked_sub(self.width)) || joins(Some(end)))
    }

    /// Where this text ends if it is in `bytes` at `at`.
    fn end(&self, bytes: &[u8], mut at: usize) -> Option<usize> {
        for want in &self.units {
            if unit(bytes, at, self.width).map(fold) != Some(*want) {
                return None;
            }
            at += self.width;
            while *want == SEP && unit(bytes, at, self.width).map(fold) == Some(SEP) {
                at += self.width;
            }
        }
        Some(at)
    }
}

/// The path `text`, and for one on a drive its MSYS form: `/c/x` for `C:\x`, which a WSL path `/mnt/c/x` holds too.
fn forms(text: &str) -> Vec<String> {
    let mut chars = text.chars();
    match (chars.next(), chars.next(), chars.next()) {
        (Some(disk), Some(DRIVE), Some(sep))
            if disk.is_ascii_alphabetic() && fold(sep.into()) == SEP =>
        {
            let msys = format!("{SLASH}{disk}{SLASH}{}", chars.as_str());
            vec![text.to_string(), msys]
        }
        _ => vec![text.to_string()],
    }
}

/// The unit of `width` bytes at `at`, the low byte first.
fn unit(bytes: &[u8], at: usize, width: usize) -> Option<u32> {
    let held = bytes.get(at..at.checked_add(width)?)?;
    Some(held.iter().rev().fold(0, |n, b| n << 8 | u32::from(*b)))
}

/// `text`'s units of `width` bytes as a needle holds them.
fn units(text: &str, width: usize) -> Vec<u32> {
    let raw: Vec<u32> = if width == WIDTHS[0] {
        text.bytes().map(u32::from).collect()
    } else {
        text.encode_utf16().map(u32::from).collect()
    };
    let mut units: Vec<u32> = raw.into_iter().map(fold).collect();
    units.dedup_by(|a, b| *a == SEP && a == b);
    units
}

/// A unit as both sides compare it: an ASCII letter in lower case, and either separator as `SEP`.
fn fold(unit: u32) -> u32 {
    match u8::try_from(unit) {
        Ok(b) if unit != BACK => b.to_ascii_lowercase().into(),
        Ok(_) => SEP,
        Err(_) => unit,
    }
}

/// The low byte of `unit`, which a file holds first.
fn low(unit: u32) -> u32 {
    unit & u32::from(u8::MAX)
}

/// The text of `bytes` from `at` in units of `width` bytes: at most `SHOWN` characters, up to the first control one.
fn shown(bytes: &[u8], at: usize, width: usize) -> String {
    let units = (at..).step_by(width).map_while(|i| unit(bytes, i, width));
    let plain = units.take(SHOWN).take_while(|u| *u >= u32::from(b' '));
    if width == WIDTHS[0] {
        let held: Vec<u8> = plain.filter_map(|u| u8::try_from(u).ok()).collect();
        String::from_utf8_lossy(&held).into_owned()
    } else {
        let held: Vec<u16> = plain.filter_map(|u| u16::try_from(u).ok()).collect();
        String::from_utf16_lossy(&held)
    }
}

#[cfg(test)]
mod tests;
