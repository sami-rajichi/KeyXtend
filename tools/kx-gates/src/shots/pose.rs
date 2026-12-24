//! What the test build hears of other programs, made up for each scene: the box in front with the text before its cursor
//! and what is marked in it, what the scroll pad finds, and what its own lists hold. The tool writes it into a file in the
//! test build's data folder and goes on only once the test build's log says that it took it
//! (`apps/keyxtend/src/posed/pose.rs`), so no text of the owner ever counts.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kx_module_api::ports::{Point, Rect};

use super::area;
use super::desk::Desk;
use super::place::Screen;
use super::table::{Dictated, Into as Line, Lang, Lists, Note, Paged, Pose, Say, Spot, Strip};

mod under;
mod written;

pub use under::Under;

/// What the file is written as first, after its own name, so the test build never reads half of it.
const PART: &str = "part";
/// The picture of the ground beside it, over which Snip's windows lie.
const GROUND: &str = "ground.raw";

/// What the scroll pad finds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    /// Nothing it could scroll.
    #[default]
    None,
    /// A page whose place nobody tells, so no frame shows.
    Unseen,
    /// A page in this box on the screen.
    At(Rect),
}

/// One pose: an empty text box in front, when nothing else is said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Told {
    /// The box in front takes a password.
    pub secret: bool,
    /// The text before its cursor.
    pub before: String,
    /// What the scroll pad finds.
    pub page: Page,
    /// The addresses known from before, the last used first, which count only in a test build that starts with them.
    pub emails: Vec<String>,
    /// The version that the test build tells, which counts only in one that starts with it.
    pub version: Option<String>,
    /// How far its keyboard hangs past the work area's right and lower edge, in pixels, which counts alike; none for a
    /// keyboard that lies on it.
    pub past: Option<[i32; 2]>,
    /// What the test build's own lists hold, and whether each place for a backup has one already.
    pub lists: (Lists, bool),
    /// What the strip of small keys finds, on which part of the screen, and that screen's dots per inch.
    pub strip: Option<(Found, Rect, u32)>,
    /// The strip's Copy shows as right after a click.
    pub copied: bool,
    /// The letters that come as the pose does, and into which line: each text of a form into the next of its lines.
    pub typed: Option<(Line, Vec<String>)>,
    /// The notice of the test build's own that its banner shows.
    pub note: Option<Note>,
    /// Where the tray icon's menu opens, as after a click there, and the language that it speaks.
    pub menu: Option<(Point, String)>,
    /// The page that the dictation bar or the Voice panel shows, in which language and with which texts.
    pub voice: Option<(String, String, Dictated)>,
    /// The page that Snip's windows show, and what lies under them.
    pub snip: Option<(String, Under)>,
}

/// What a telling on the way goes by.
#[derive(Debug, Clone)]
pub struct With<'a> {
    /// The scene's language.
    pub lang: &'a Lang,
    /// The room above the keyboard.
    pub room: Rect,
    /// What the pictures of Dictation say, by the language.
    pub said: &'a BTreeMap<String, Dictated>,
    /// What lies under Snip's windows, in a scene that shows them.
    pub under: Option<Under>,
}

/// What the strip of small keys comes for, with its place on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// Marked words on one line.
    Marked(Rect),
    /// A caret after a click.
    Caret(Rect),
}

/// The text that `lang` has for `name`.
fn word(lang: &Lang, name: &str) -> Result<String, String> {
    let word = lang.words.get(name).cloned();
    word.ok_or_else(|| format!("{} has no word {name:?}", lang.name))
}

impl Told {
    /// What a test build must know as it starts: the addresses `known`, the version it tells and how far its keyboard
    /// hangs `past` the work area.
    pub fn first(known: &[String], version: Option<&String>, past: Option<[i32; 2]>) -> Self {
        Self {
            emails: known.to_vec(),
            version: version.cloned(),
            past,
            ..Self::default()
        }
    }

    /// What `pose` says in `lang`, over the scene's `desk` on `screen` at the scale the test build is drawn at, with the lists
    /// it names among `made`.
    pub fn of(
        pose: &Pose,
        lang: &Lang,
        (desk, screen): (&Desk, Screen),
        made: &BTreeMap<String, BTreeMap<String, Lists>>,
    ) -> Result<Self, String> {
        let lists = |name: &String| {
            let lists = made.get(name).and_then(|all| all.get(&lang.name)).cloned();
            lists.ok_or_else(|| format!("{} has no lists {name:?}", lang.name))
        };
        let strip = |strip| {
            let (spot, found): (_, fn(Rect) -> Found) = match strip {
                Strip::Marked => (Spot::Chosen, Found::Marked),
                Strip::Caret => (Spot::Caret, Found::Caret),
            };
            let at = desk
                .whole_of(&spot)
                .ok_or("nothing is marked on the desk")?;
            Ok::<_, String>((found(at), screen.work, screen.dpi))
        };
        let page = match &pose.page {
            None => Page::None,
            Some(Paged::Unseen) => Page::Unseen,
            Some(Paged::Thing(name)) => {
                let at = desk.sheet_of(&Spot::Thing(name.clone()));
                Page::At(at.ok_or_else(|| format!("no page {name:?} lies on the desk"))?)
            }
        };
        let before = pose.before.as_ref();
        Ok(Self {
            secret: pose.secret,
            before: before.map_or_else(|| Ok(String::new()), |name| word(lang, name))?,
            page,
            lists: (
                pose.lists
                    .as_ref()
                    .map(lists)
                    .transpose()?
                    .unwrap_or_default(),
                pose.backed,
            ),
            strip: pose.strip.map(strip).transpose()?,
            ..Self::default()
        })
    }

    /// It after `say`, which goes by `with`.
    pub fn then(&self, say: &Say, with: &With) -> Result<Self, String> {
        let lang = with.lang;
        let mut next = Self {
            copied: false,
            typed: None,
            note: None,
            menu: None,
            voice: None,
            snip: None,
            ..self.clone()
        };
        match say {
            Say::Away => {}
            Say::Copied => next.copied = true,
            Say::Note(note) => next.note = Some(*note),
            Say::Menu(at) => next.menu = Some((area::point(with.room, *at), lang.name.clone())),
            Say::Voice(page) => {
                let own = with.said.get(&lang.name).cloned();
                let own = own.ok_or_else(|| format!("{} says nothing for Dictation", lang.name))?;
                next.voice = Some((page.clone(), lang.name.clone(), own));
            }
            Say::Snip(page) => {
                let under = with.under.clone().ok_or("the scene takes no part")?;
                next.snip = Some((page.clone(), under));
            }
            Say::Typed { into, word: name } => {
                let letters = word(lang, name)?;
                if *into == Line::Box {
                    next.before.push_str(&letters);
                }
                next.typed = Some((*into, vec![letters]));
            }
            Say::Login => {
                let login = self.lists.0.logins.first();
                let login = login.ok_or("the scene's lists hold no login")?;
                next.typed = Some((Line::Fill, login.to_vec()));
            }
        }
        Ok(next)
    }
}

/// The poses of one run.
pub struct Poser {
    /// Their file.
    pub file: PathBuf,
    /// The last one's number.
    last: Cell<i64>,
}

impl Poser {
    /// The poses in the file `name` of the test build's data folder `data`.
    pub fn new(data: &Path, name: &str) -> Self {
        Self {
            file: data.join(name),
            last: Cell::new(0),
        }
    }

    /// Lays the picture of the ground, `bgra` by rows, beside the poses for the next one that shows Snip.
    pub fn lay(&self, bgra: &[u8]) -> Result<(), String> {
        let written = std::fs::write(self.file.with_file_name(GROUND), bgra);
        written.map_err(|e| format!("the ground under Snip was not written: {}", e.kind()))
    }

    /// Writes `pose` as a new one: its number.
    pub fn tell(&self, pose: &Told) -> Result<i64, String> {
        let number = self.last.get() + 1;
        let part = self.file.with_extension(PART);
        let write = || {
            std::fs::write(&part, pose.text(number))?;
            std::fs::rename(&part, &self.file)
        };
        // Neither path is named, as they lie in a folder of this PC.
        write().map_err(|e| format!("what the test build hears was not written: {}", e.kind()))?;
        self.last.set(number);
        Ok(number)
    }
}

/// The test build's `log` says with `line` that it took the pose `number`.
pub fn taken(log: &str, line: &str, number: i64) -> bool {
    let said = log.lines().filter_map(|l| l.split_once(line));
    said.map(|(_, n)| n.trim()).any(|n| n == number.to_string())
}

#[cfg(test)]
mod tests;
