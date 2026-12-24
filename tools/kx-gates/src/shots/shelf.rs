//! The book's shelf: the cut pictures in the website's folder and the list of them with their marks. Each picture goes
//! in with its line at once, so a run that breaks off leaves a picture and its line, or neither.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use kx_module_api::ports::Rect;
use serde::{Deserialize, Serialize};

/// What the list starts with when it is new.
const HEAD: &str = "# The pictures of the running keyboard that the lessons show, with their marks, written by `kx-gates shots`:\n\
                    # take them again rather than edit.\n";
/// Starts a line that is a note.
const NOTE: char = '#';
/// The ending of a file while it is written.
const HALF: &str = "part";
/// The language of a picture that serves every one.
pub const ALL: &str = "all";
/// Two sizes on the page are one when they differ by less than a unit divided by this.
const SAME: f64 = 4.0;
/// The pictures' file ending.
pub const EXT: &str = "png";

/// A number that is written without a point when it is whole, and read either way.
mod number {
    use serde::{Deserialize, Deserializer, Serializer};

    use crate::shots::area::whole;

    /// Writes `v`.
    #[allow(
        clippy::trivially_copy_pass_by_ref,
        reason = "Serde hands a field over by reference."
    )]
    pub fn serialize<S: Serializer>(v: &f64, to: S) -> Result<S::Ok, S::Error> {
        let near = whole(*v);
        if (f64::from(near) - v).abs() < f64::EPSILON {
            to.serialize_i32(near)
        } else {
            to.serialize_f64(*v)
        }
    }

    /// Reads one.
    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<f64, D::Error> {
        f64::deserialize(from)
    }
}

/// One picture's line in the list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The shot's name.
    pub name: String,
    /// Its language, or `ALL`.
    pub lang: String,
    /// Its look.
    pub look: String,
    /// Its width and height in pixels.
    pub size: [i32; 2],
    /// Pixels to a page unit.
    #[serde(with = "number")]
    pub scale: f64,
    /// It shows the running program, and is no stand-in.
    pub real: bool,
    /// Its marks: left, top, width and height in its pixels.
    #[serde(default)]
    pub marks: BTreeMap<String, [i32; 4]>,
}

/// The list as its file holds it.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    #[serde(default)]
    shot: Vec<Entry>,
}

/// A box as a mark.
pub fn mark(r: Rect) -> [i32; 4] {
    [r.x, r.y, r.w, r.h]
}

/// `<name>-<lang>-<look>`, as every file of a picture is called.
pub fn stem(name: &str, lang: &str, look: &str) -> String {
    [name, lang, look].join("-")
}

impl Entry {
    /// What tells it from the others, in the list's order.
    fn key(&self) -> (&str, &str, &str) {
        (&self.name, &self.lang, &self.look)
    }

    /// It takes the place of `old`: the same shot in the same look and language, or either serves every language.
    fn replaces(&self, old: &Self) -> bool {
        let lang = old.lang == self.lang || [&old.lang, &self.lang].iter().any(|l| *l == ALL);
        lang && (&old.name, &old.look) == (&self.name, &self.look)
    }

    /// Its picture's file name.
    fn file(&self) -> String {
        format!("{}.{EXT}", stem(&self.name, &self.lang, &self.look))
    }
}

/// `e` at `path` in words.
fn at(path: &Path, e: &dyn std::fmt::Display) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    format!("{name}: {e}")
}

/// Writes `bytes` to `path` whole or not at all.
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let half = path.with_extension(HALF);
    let done = fs::write(&half, bytes).and_then(|()| fs::rename(&half, path));
    done.map_err(|e| {
        let _ = fs::remove_file(&half);
        at(path, &e)
    })
}

/// Deletes the file `path`; one that is not there is fine.
fn gone(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(at(path, &e)),
        _ => Ok(()),
    }
}

/// The website's folders for the pictures.
#[derive(Debug, Clone)]
pub struct Shelf {
    pictures: PathBuf,
    list: PathBuf,
}

impl Shelf {
    /// The shelf in the website's folder `site`, which must be there: the folder `pictures`, made when missing, and the
    /// file `list`.
    pub fn open(site: &Path, pictures: &str, list: &str) -> Result<Self, String> {
        if !site.is_dir() {
            return Err(at(site, &"the website's folder is not there"));
        }
        let shelf = Self {
            pictures: site.join(pictures),
            list: site.join(list),
        };
        fs::create_dir_all(&shelf.pictures).map_err(|e| at(&shelf.pictures, &e))?;
        shelf.read()?;
        Ok(shelf)
    }

    /// The notes at the top of the list, and its lines; a list that is not there yet is empty.
    fn read(&self) -> Result<(String, List), String> {
        let text = match fs::read_to_string(&self.list) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Ok((HEAD.to_string(), List::default()));
            }
            Err(e) => return Err(at(&self.list, &e)),
        };
        let notes = text.lines().take_while(|l| l.starts_with(NOTE));
        let head: String = notes.flat_map(|l| [l, "\n"]).collect();
        let list = toml::from_str(&text).map_err(|e| at(&self.list, &e))?;
        Ok((head, list))
    }

    /// Puts the picture `png` on the shelf with its line `entry`, and takes away those it `replaces`.
    pub fn put(&self, entry: &Entry, png: &[u8]) -> Result<(), String> {
        let (head, mut list) = self.read()?;
        let old: Vec<Entry> = list.shot.extract_if(.., |e| entry.replaces(e)).collect();
        list.shot.push(entry.clone());
        list.shot.sort_by(|a, b| a.key().cmp(&b.key()));
        let body = toml::to_string(&list).map_err(|e| at(&self.list, &e))?;
        write(&self.pictures.join(entry.file()), png)?;
        write(&self.list, format!("{head}\n{body}").as_bytes())?;
        let old = old.iter().map(Entry::file).filter(|f| *f != entry.file());
        old.map(|file| self.pictures.join(file))
            .try_for_each(|path| gone(&path))
    }

    /// The shots among `names` whose pictures of the running app are not all as large on the page.
    pub fn uneven<'a>(&self, names: impl Iterator<Item = &'a str>) -> Result<Vec<String>, String> {
        let (_, list) = self.read()?;
        let uneven = |name: &&str| {
            let own = list.shot.iter().filter(|e| e.real && e.name == **name);
            let units = |e: &Entry| e.size.map(|v| f64::from(v) / e.scale);
            let mut sizes = own.map(units);
            let first = sizes.next().unwrap_or_default();
            let far = |s: [f64; 2]| (0..2).any(|n| (s[n] - first[n]).abs() * SAME > 1.0);
            sizes.any(far)
        };
        Ok(names.filter(uneven).map(str::to_string).collect())
    }
}

#[cfg(test)]
mod tests;
