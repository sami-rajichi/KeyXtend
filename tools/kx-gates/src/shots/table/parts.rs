//! The parts of `[shots]` that its scenes are played with: how large, in which looks and languages, and on which desk.

use std::collections::BTreeMap;
use std::path::PathBuf;

use kx_module_api::is_rtl;
use kx_theme::{Mode, Rgba};
use serde::{Deserialize, Deserializer};

use super::paper::{Field, Letter, Page};

/// Shares of a width and a height.
pub type At = [f64; 2];

/// Reads `#RRGGBB` as a colour.
fn colour<'de, D: Deserializer<'de>>(d: D) -> Result<Rgba, D::Error> {
    let text = String::deserialize(d)?;
    Rgba::parse(&text).map_err(serde::de::Error::custom)
}

/// `[shots.film]`: what a film may take, and what it must show.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Film {
    /// The most memory one scene's copies may take, in MB.
    pub max_mb: u64,
    /// The share of a marked thing's width and height that must have been drawn before it counts as on the screen.
    pub shown: f64,
}

/// `[[zoom]]`: how large the test build is drawn for a scene, and where its windows stand.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zoom {
    /// Its name, which its scenes give.
    pub name: String,
    /// Pixels to a unit of the app and of the desk.
    pub app: f64,
    /// The keyboard's own size, as its settings take it.
    pub keyboard: f64,
    /// Where the keyboard stands across the work area: the share of the room left beside it that lies at its left.
    pub across: f64,
    /// App units between it and the work area's lower edge; below zero, so much of it lies past the edge.
    pub lift: f64,
    /// Settings opens in it, so many app units wide, in the work area's upper right corner.
    #[serde(default)]
    pub settings: Option<u32>,
    /// The look that the test build has in it on every ground; the ground's own without it.
    #[serde(default)]
    pub wears: Option<Wears>,
    /// The keyboard shows its side block.
    #[serde(default = "yes")]
    pub side: bool,
    /// The version that the test build tells, which is a development build otherwise.
    #[serde(default)]
    pub version: Option<String>,
    /// Settings of its own, by section, over those that every test build has.
    #[serde(default)]
    pub own: toml::Table,
}

/// What a switch is that nobody turned off.
fn yes() -> bool {
    true
}

/// A theme with its light or dark.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wears {
    /// The theme's id.
    pub theme: String,
    /// `light` or `dark`, as `[ui] mode` takes it.
    pub mode: String,
}

impl Zoom {
    /// The theme of the test build and its light or dark on the ground of `look`.
    pub fn dress<'a>(&'a self, look: &'a Look) -> (&'a str, &'a str) {
        let own = self.wears.as_ref().map(|w| (&*w.theme, &*w.mode));
        own.unwrap_or((&look.theme, &look.mode))
    }
}

/// `[shots.note]`: the line on the ground that says how to end a run.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotePlace {
    /// Where it begins, as shares of the screen.
    pub at: At,
    /// Pixels to a unit of its font.
    pub scale: f64,
}

/// The pointer that a picture holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pointed {
    /// None: it must lie outside.
    None,
    /// The arrow.
    #[default]
    Arrow,
    /// The thin one over text.
    Beam,
}

/// `[shots.palette]`: when a picture takes a palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// The most colours it holds.
    pub most: usize,
    /// How far it may move a colour in any channel.
    pub off_by: u8,
}

/// `[[shots.look]]`: a theme with its light or dark, and the desk's colours beside it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Its name, which the files carry.
    pub name: String,
    /// The theme's id.
    pub theme: String,
    /// `light` or `dark`, as `[ui] mode` takes it.
    pub mode: String,
    /// The page's paper.
    #[serde(deserialize_with = "colour")]
    pub ground: Rgba,
    /// The theme's token whose colour the words and lines take.
    pub ink: String,
    /// A file's sheet.
    #[serde(deserialize_with = "colour")]
    pub sheet: Rgba,
    /// A folder.
    #[serde(deserialize_with = "colour")]
    pub folder: Rgba,
}

impl Look {
    /// Its light or dark, as the theme's palettes take it.
    pub fn mode(&self) -> Result<Mode, String> {
        mode_of(&self.mode)
            .ok_or_else(|| format!("shots: look {}: no mode {:?}", self.name, self.mode))
    }
}

/// The mode that a theme names `name`.
pub fn mode_of(name: &str) -> Option<Mode> {
    Mode::ALL.into_iter().find(|m| m.key() == name)
}

/// `[[shots.lang]]`: a language with the desk's words.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lang {
    /// Its ISO 639 code, which the files carry.
    pub name: String,
    /// Its font in `[shots.font]`.
    pub font: String,
    /// The empty column before the menu's words, in units, which the badge, the pointer and the burst lie over.
    pub lead: f64,
    /// The menu's rows, from the top.
    pub menu: Vec<String>,
    /// The names and the lines, by the name a scene gives them.
    pub words: BTreeMap<String, String>,
    /// The words that the row over the keys must offer in each of its views, the first at its left.
    pub chips: BTreeMap<String, Vec<String>>,
    /// The lines under the heading of a page of text.
    pub page: Vec<String>,
    /// What the ground says of how to end a run.
    pub note: String,
}

impl Lang {
    /// It reads right to left, as its menu shows.
    pub fn rtl(&self) -> bool {
        self.menu.first().is_some_and(|row| is_rtl(row))
    }
}

/// `[shots.font.*]`: a font file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Font {
    /// The file, from the settings files' folder.
    pub file: PathBuf,
    /// The family it holds.
    pub family: String,
    /// The size in units.
    pub px: u32,
}

/// `[shots.desk]`: how the desk is drawn, in units and in shares of the ink.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Desk {
    /// A sheet's or a folder's width and height.
    pub sheet: [f64; 2],
    /// The side of the folded corner.
    pub fold: f64,
    /// The folder's flap.
    pub flap: [f64; 2],
    /// The lines around them.
    pub line: f64,
    /// How strong those lines are.
    pub line_share: f32,
    /// Between a thing and its name.
    pub name_gap: f64,
    /// The room around a chosen thing.
    pub pick_pad: f64,
    /// How dark it is there.
    pub pick_share: f32,
    /// How far a sheet looks out of the folder it was dropped into.
    pub peek: f64,
    /// How much of a thing's strength its old place keeps while it is carried.
    pub pale_share: f32,
    /// The width of the boxes that mark where the marked text begins and ends.
    pub end: f64,
    /// A box one types in.
    pub field: Field,
    /// A page of text.
    pub page: Page,
    /// A letter without a word.
    pub letter: Letter,
    /// A menu row's height.
    pub row: f64,
    /// The room after the menu's widest word.
    pub menu_pad: f64,
    /// How strong the line around the menu is.
    pub menu_line_share: f32,
    /// How dark the row under the pointer is.
    pub row_share: f32,
    /// How far the menu's shadow falls and reaches.
    pub shadow: [f64; 2],
    /// How dark the shadow is at the menu's edge.
    pub shadow_share: f32,
    /// How far the pointer moves before a row lights.
    pub wake: f64,
    /// Where the pointer waits, as shares of the room above the keyboard.
    pub park: At,
}

/// What a thing on the desk is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A sheet with a name.
    File,
    /// A folder with a name.
    Folder,
    /// A line of text.
    Line,
    /// A box one types in, with a line of text and the caret after it.
    Field,
    /// A page of text under its heading.
    Page,
    /// A letter whose lines are grey bars, so it shows no word.
    Letter,
}

impl Kind {
    /// It holds one line that is set as text.
    pub fn text(self) -> bool {
        matches!(self, Self::Line | Self::Field)
    }

    /// Words belong to it, with a name or without.
    pub fn worded(self) -> bool {
        self.text() || self == Self::Page
    }
}

/// A thing on a scene's desk.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placed {
    /// What it is.
    pub kind: Kind,
    /// Its name in the scene, and its word's in the language.
    pub name: String,
    /// Where its middle lies, as shares of the room above the keyboard.
    pub at: At,
    /// How far from there, in units to the right and down; Arabic goes as far to the left.
    #[serde(default)]
    pub by: At,
    /// It shows no name.
    #[serde(default)]
    pub bare: bool,
    /// The part of its text that is marked from the start, by its name among the language's words.
    #[serde(default)]
    pub marked: Option<String>,
    /// How many units wide a box one types in or a letter is, where it needs another width than `Desk` gives.
    #[serde(default)]
    pub wide: Option<u32>,
}
