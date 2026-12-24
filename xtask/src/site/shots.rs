//! The pictures of the running app, from `shots.toml`: each shot stands once per language, or once for all when it shows
//! no word, and per lamp, with its size on the page and the places in it that the page's numbers point at.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize, Serializer};

use super::faults::Faults;
use super::pictures::Pictures;
use super::sources::File;
use crate::devtools::paths::SEP;

/// The table's file under the sources' folder, and the pictures' folder among the others.
pub(super) const SHOTS: &str = "shots.toml";
pub(super) const FOLDER: &str = "shots";
/// The language of a shot without words.
const ALL: &str = "all";

/// Which shots a page needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Need {
    /// None: it is the page that draws those that stand in.
    None,
    /// Any, also those that only stand in for one of the running app.
    Any,
    /// Only those of the running app: it is the page to be published.
    Real,
}

/// The lamps a shot is taken by, as its file and its class on the page name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Look {
    Day,
    Evening,
}

impl Look {
    pub(super) const ALL: [Self; 2] = [Self::Day, Self::Evening];

    /// Its name.
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Evening => "evening",
        }
    }
}

/// One picture, with its size in pixels, how many of them a unit of the page has, and its marks as boxes of `x`, `y`,
/// width and height.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Shot {
    name: String,
    lang: String,
    pub look: Look,
    pub size: [u32; 2],
    #[serde(serialize_with = "short")]
    scale: f64,
    /// It shows the running app; else it only stands in for such a picture.
    pub real: bool,
    #[serde(default)]
    marks: BTreeMap<String, [u32; 4]>,
}

/// Writes a number without a fraction as a whole one.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a field so")]
fn short<S: Serializer>(scale: &f64, to: S) -> Result<S::Ok, S::Error> {
    match format!("{scale}").parse() {
        Ok(whole) => to.serialize_u32(whole),
        Err(_) => to.serialize_f64(*scale),
    }
}

/// The table as its file has it.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    #[serde(default)]
    pub shot: Vec<Shot>,
}

/// Every shot, by its name, its language and its lamp.
#[derive(Debug, Default)]
pub(super) struct Shots {
    file: String,
    all: BTreeMap<(String, String, Look), Shot>,
    /// The page needs none, so it is written without them.
    pub without: bool,
}

impl Shot {
    /// Its picture's file name without its ending.
    pub(super) fn stem(&self) -> String {
        format!("{}-{}-{}", self.name, self.lang, self.look.key())
    }

    /// Its picture's name.
    pub(super) fn picture(&self) -> String {
        format!("{FOLDER}{SEP}{}.png", self.stem())
    }

    /// Its width and height in whole units of the page.
    pub(super) fn units(&self) -> [String; 2] {
        self.size
            .map(|px| format!("{:.0}", f64::from(px) / self.scale))
    }

    /// Where its mark `name` lies, in hundredths of its size.
    pub(super) fn mark(&self, name: &str) -> Option<[f64; 4]> {
        let [x, y, w, h] = *self.marks.get(name)?;
        let [wide, high] = self.size;
        let share = |part: u32, all: u32| f64::from(part) * 100.0 / f64::from(all);
        Some([
            share(x, wide),
            share(y, high),
            share(w, wide),
            share(h, high),
        ])
    }

    /// Refuses a picture without a size or a scale, and a mark outside it.
    fn check(&self) -> Result<(), String> {
        let [wide, high] = self.size;
        let name = self.picture();
        if wide == 0 || high == 0 || !self.scale.is_normal() || self.scale < 0.0 {
            return Err(format!("{name} has no scale or no size"));
        }
        let inside = |[x, y, w, h]: &[u32; 4]| {
            let ends = [x.checked_add(*w), y.checked_add(*h)];
            *w > 0
                && *h > 0
                && ends[0].is_some_and(|e| e <= wide)
                && ends[1].is_some_and(|e| e <= high)
        };
        match self.marks.iter().find(|(_, b)| !inside(b)) {
            Some((mark, _)) => Err(format!("{name}: its mark {mark} lies outside it")),
            None => Ok(()),
        }
    }

    /// Whether its picture among `pictures` has the size it names, or why not.
    fn fits(&self, pictures: &Pictures) -> Result<(), String> {
        let ([a, b], [c, d]) = (pictures.size(&self.picture())?, self.size);
        if [a, b] == [c, d] {
            return Ok(());
        }
        Err(format!("{} is {a}×{b} and not {c}×{d}", self.picture()))
    }
}

impl Shots {
    /// Reads the table `file` for `languages` and holds it to its `pictures` and to what the page needs; a site without
    /// one has no shots.
    pub(super) fn read(
        file: &File,
        languages: &[String],
        pictures: &Pictures,
        need: Need,
        faults: &mut Faults,
    ) -> Self {
        let mut found = Self {
            file: file.name.clone(),
            without: need == Need::None,
            ..Self::default()
        };
        if found.without {
            return found;
        }
        let table = toml::from_str(&file.body).unwrap_or_else(|e| {
            faults.add(&file.name, format!("did not read: {}", e.message()));
            Table::default()
        });
        for shot in table.shot {
            if let Err(why) = shot.check().and_then(|()| shot.fits(pictures)) {
                faults.add(&file.name, why);
            }
            let key = (shot.name.clone(), shot.lang.clone(), shot.look);
            if need == Need::Real && !shot.real {
                let why = "is a stand-in, which no page to be published takes";
                faults.add(&file.name, format!("{} {why}", shot.name));
            }
            if let Some(old) = found.all.insert(key, shot) {
                faults.add(&file.name, format!("{} is there twice", old.picture()));
            }
        }
        found.complete(languages, faults);
        found
    }

    /// Refuses a shot that lacks a language or a lamp, or whose pictures have not one size on the page.
    fn complete(&self, languages: &[String], faults: &mut Faults) {
        let names: BTreeSet<&String> = self.all.keys().map(|(name, ..)| name).collect();
        for name in names {
            let own = self.langs(name);
            let once = own.contains(ALL);
            for lang in own.iter().filter(|&&l| l != ALL) {
                let why = if !languages.iter().any(|l| l == lang) {
                    format!("{name} is there for {lang}, which is no language")
                } else if once {
                    format!("{name} is there for all languages and for {lang}")
                } else {
                    continue;
                };
                faults.add(&self.file, why);
            }
            if once {
                self.same_size(name, &[ALL], faults);
            } else {
                let all: Vec<&str> = languages.iter().map(String::as_str).collect();
                self.same_size(name, &all, faults);
            }
        }
    }

    /// The languages the shot `name` is there for.
    fn langs(&self, name: &str) -> BTreeSet<&str> {
        let own = self.all.keys().filter(|(n, ..)| n == name);
        own.map(|(_, lang, _)| lang.as_str()).collect()
    }

    /// Refuses the shot `name` if it lacks a lamp in one of `langs`, or has not one size on the page.
    fn same_size(&self, name: &str, langs: &[&str], faults: &mut Faults) {
        let mut size = None;
        for (lang, look) in langs.iter().flat_map(|l| Look::ALL.map(|k| (l, k))) {
            let Some(shot) = self.exact(name, lang, look) else {
                let why = format!("{name} lacks its picture for {lang} by {}", look.key());
                faults.add(&self.file, why);
                continue;
            };
            if *size.get_or_insert(shot.units()) != shot.units() {
                let why = format!(
                    "{} has another size on the page than the first",
                    shot.picture()
                );
                faults.add(&self.file, why);
            }
        }
    }

    fn exact(&self, name: &str, lang: &str, look: Look) -> Option<&Shot> {
        self.all.get(&(name.to_owned(), lang.to_owned(), look))
    }

    /// The picture of the shot `name` by the lamp `look`, in `lang` or for all languages.
    pub(super) fn find(&self, name: &str, lang: &str, look: Look) -> Result<&Shot, String> {
        let found = self.exact(name, lang, look);
        let found = found.or_else(|| self.exact(name, ALL, look));
        found.ok_or_else(|| format!("no shot is named {name}"))
    }
}
