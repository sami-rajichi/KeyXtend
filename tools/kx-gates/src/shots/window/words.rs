//! How long the title of Settings, the names in its list, the word on Advanced and a row's choices are, in the fonts that
//! the app draws a look in, so the rehearsal knows what the pointer would cover and a picture's edge would cut.

use std::collections::BTreeMap;
use std::path::Path;

use kx_module_api::page::{Choices, Control, Row, Section, Style};
use kx_module_api::ports::Rect;
use kx_theme::assets::FontFiles;
use kx_theme::{Cap, Look, SettingsShape};
use windows::Win32::Graphics::Gdi::{FW_BOLD, FW_SEMIBOLD};

use super::pages::{self, Stand};
use super::{ADVANCED, Window, sections};
use crate::ftl;
use crate::shots::area::whole;
use crate::shots::letters::{Letters, gdi::Book};
use crate::shots::table::Lang;

/// Words are measured so much larger, so whole pixels count tenths of a unit.
const TENTHS: f64 = 10.0;
/// The texts' keys: a section's name before its own, the title with the variable for that name, and Advanced's word.
const NAME: &str = "set-section.";
const TITLE: (&str, &str) = ("set-window.header", "section");
const WORD: &str = "set-control.advanced";
/// What a row's texts' keys begin with, and what parts the words of its name.
const ROW: &str = "set-";
const JOIN: &str = "-";

/// The words' lengths in one language and look, in units.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    /// Each section's name, plain and as the one that is lit.
    names: Vec<[f64; 2]>,
    /// The window's title over each section.
    titles: Vec<f64>,
    /// The word on Advanced.
    advanced: f64,
    /// The choices of each row that shows them as words side by side: how far from the row's controls' end each begins, and
    /// its width.
    choices: BTreeMap<String, Vec<[f64; 2]>>,
    /// They read from the right.
    rtl: bool,
}

/// The fonts of a look for one direction, and where the bundled ones lie.
struct Fonts<'a> {
    dir: &'a Path,
    files: FontFiles,
    families: &'a [String],
    rtl: bool,
}

impl Fonts<'_> {
    /// The first family that Windows has or the app brings along, `px` units high and as strong as `weight`.
    fn book(&self, px: f64, weight: u32) -> Result<Book, String> {
        let mut why = "the look names no font".to_string();
        for family in self.families {
            for file in self.files.files(family).unwrap_or_default() {
                Book::add(&self.dir.join(file), family)?;
            }
            match Book::named(family, (whole(px * TENTHS), weight), self.rtl) {
                Ok(book) => return Ok(book),
                Err(e) => why = e,
            }
        }
        Err(why)
    }

    /// How long each of `texts` is, `px` units high, which Qt rounds; strong letters as long as those of the next stronger
    /// font, which some are drawn in.
    fn long(&self, texts: &[String], (px, weight): (f64, u16)) -> Result<Vec<f64>, String> {
        let weight = u32::from(weight);
        let bold = if weight < FW_SEMIBOLD.0 {
            weight
        } else {
            weight.max(FW_BOLD.0)
        };
        let px = px.round();
        let books = [self.book(px, weight)?, self.book(px, bold)?];
        let long = |text: &String| {
            let [a, b] = [books[0].size(text)?, books[1].size(text)?];
            Ok(f64::from(a.0.max(b.0)) / TENTHS)
        };
        texts.iter().map(long).collect()
    }

    /// How much larger the words on the page are than the window's own numbers in `look`.
    fn grown(&self, look: &Look) -> f64 {
        if self.rtl {
            f64::from(look.arabic_scale)
        } else {
            1.0
        }
    }

    /// The choices of each row that shows them as words in a window of `shape` in `look` and the language `lang`, as `Words`
    /// holds them.
    fn choices(
        &self,
        (shape, look): (&SettingsShape, &Look),
        lang: &str,
    ) -> Result<BTreeMap<String, Vec<[f64; 2]>>, String> {
        let px = f64::from(shape.controls.segment_px[4]) * self.grown(look);
        let weight = if matches!(look.cap, Cap::Flat {}) {
            shape.controls.selector_weight
        } else {
            look.legend_weight
        };
        let rows = pages::all().filter_map(|(id, row)| Some((id, worded(row)?)));
        let each = rows.map(|(id, keys)| {
            let said = keys.iter().map(|key| ftl::of(lang, key));
            let said: Vec<String> = said.collect::<Result<_, _>>()?;
            let wide = self.long(&said, (px, weight))?;
            Ok((id.to_string(), beside(&wide, shape, look)))
        });
        each.collect()
    }
}

/// The keys of the choices' names on `row`, which shows them as words; none on any other row.
fn worded(row: &Row) -> Option<Vec<String>> {
    let (Some(Style::Segments), Control::Choice(Choices::Listed(all))) = (row.style, &row.control)
    else {
        return None;
    };
    let section = toml::Value::try_from(row.section).ok()?;
    let (section, key) = (section.as_str()?, row.key.replace('_', JOIN));
    let name = |id: &toml::Value| Some(format!("{ROW}{section}{JOIN}{key}.{}", id.as_str()?));
    all.iter().map(name).collect()
}

/// `long`, the words of one row, as `choices` holds them: with the paddings of `shape` in `look`, side by side up to the
/// end.
fn beside(long: &[f64], shape: &SettingsShape, look: &Look) -> Vec<[f64; 2]> {
    let c = &shape.controls;
    let ([_, usual, crowded, apart, ..], [around, close, ..]) =
        (c.segment_px.map(f64::from), c.selector_px.map(f64::from));
    let sunk = matches!(look.cap, Cap::Flat {});
    let pad = if long.len() < c.crowd.into() {
        usual
    } else {
        crowded
    };
    let (gap, mut end) = if sunk { (close, around) } else { (apart, 0.0) };
    let mut all: Vec<_> = long
        .iter()
        .rev()
        .map(|w| {
            let w = (w + 2.0 * pad).ceil();
            let from = end + w;
            end = from + gap;
            [from, w]
        })
        .collect();
    all.reverse();
    all
}

impl Words {
    /// The words of a window of `shape` in `lang` and `look`, whose bundled fonts lie in `fonts`.
    pub fn new(
        shape: &SettingsShape,
        look: &Look,
        lang: &Lang,
        fonts: &Path,
    ) -> Result<Self, String> {
        let rtl = lang.rtl();
        let of = Fonts {
            dir: fonts,
            files: FontFiles::shipped().map_err(|e| e.to_string())?,
            families: if rtl {
                &look.arabic_fonts
            } else {
                &look.latin_fonts
            },
            rtl,
        };
        let name = |s: String| ftl::of(&lang.name, &format!("{NAME}{s}"));
        let names: Vec<String> = sections().map(name).collect::<Result<_, _>>()?;
        let (before, after) = ftl::parted(&lang.name, TITLE.0, TITLE.1)?;
        let titles: Vec<String> = names
            .iter()
            .map(|n| [&*before, n, &after].concat())
            .collect();
        let titles = of.long(&titles, (shape.title_px.into(), shape.title_weight))?;
        let px = f64::from(shape.rail_text_px);
        let plain = of.long(&names, (px, look.legend_weight))?;
        let lit = of.long(&names, (px, shape.title_weight))?;
        let px = f64::from(shape.page.button_px[4]) * of.grown(look);
        let word = [ftl::of(&lang.name, WORD)?];
        let word = of.long(&word, (px, look.legend_weight))?;
        Ok(Self {
            choices: of.choices((shape, look), &lang.name)?,
            names: plain.into_iter().zip(lit).map(|(p, l)| [p, l]).collect(),
            titles,
            advanced: word[0],
            rtl,
        })
    }

    /// The choices of the row `id`, an owner and a key, as `Words` holds them; none when it does not show them as words.
    pub fn choices(&self, id: &str) -> Option<&[[f64; 2]]> {
        self.choices.get(id).map(Vec::as_slice)
    }
}

impl Window {
    /// Where the names in its list lie, its title, and the word on Advanced when that shows, while it stands at `on`: each
    /// as high as its letters.
    pub fn words(&self, words: &Words, on: &Stand) -> Vec<Rect> {
        let high = f64::from(self.shape.rail_text_px);
        let pad = f64::from(self.shape.rail_px[2]);
        let icon: f64 = self.shape.rail_icon_px.map(f64::from).iter().sum();
        let line = |(n, long): (usize, &[f64; 2])| {
            let [x, y, w, h] = self.line(n);
            let long = long[usize::from(Section::ALL[n] == on.section)];
            let left = if words.rtl {
                x + w - pad - long
            } else {
                x + pad + icon
            };
            self.on([left, y + (h - high) / 2.0, long, high])
        };
        let mut all: Vec<Rect> = words.names.iter().enumerate().map(line).collect();
        let lit = Section::ALL.iter().position(|s| *s == on.section);
        all.extend(lit.map(|n| self.on(self.title(words.titles[n], words.rtl))));
        if let Some([x, y, w, h]) = self.head(ADVANCED, on) {
            let end = f64::from(self.shape.page.button_px[2]);
            let left = x + w - end - words.advanced;
            all.push(self.on([left, y + (h - high) / 2.0, words.advanced, high]));
        }
        all
    }

    /// The title's box, `long` units long, in units: beside the grip, or from the right beside Minimise, and cut where it
    /// is longer than the room between them.
    fn title(&self, long: f64, rtl: bool) -> [f64; 4] {
        let s = &self.shape;
        let [button, gap] = [s.button_px[0], s.head_gap_px].map(f64::from);
        let start = f64::from(s.head_pad_px[0]) + f64::from(s.app_px) + button + 2.0 * gap;
        let end = self.size[0] - f64::from(s.head_pad_px[1]) - 2.0 * (button + gap);
        let (long, high) = (long.min(end - start), f64::from(s.title_px));
        let left = if rtl { end - long } else { start };
        [left, (f64::from(s.head_px) - high) / 2.0, long, high]
    }
}
