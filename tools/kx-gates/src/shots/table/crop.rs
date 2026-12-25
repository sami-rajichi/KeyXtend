//! Boxes on the screen by what they hold: a picture's own and the one a scene copies.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{At, Spot};

/// Whose words a box holds.
#[derive(Debug, Clone, Copy)]
pub struct Reads<'a> {
    /// The language's name.
    pub lang: &'a str,
    /// The look's name.
    pub look: &'a str,
    /// The desk is mirrored, as for Arabic.
    pub rtl: bool,
}

#[cfg(test)]
impl<'a> Reads<'a> {
    /// `lang` in the look of the day.
    pub fn day(lang: &'a str, rtl: bool) -> Self {
        let look = "day";
        Self { lang, look, rtl }
    }
}

/// A box on the screen, by what it holds.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Crop {
    /// The whole of a thing.
    Fit(Whole),
    /// A box of a given size beside a thing.
    Page(Page),
}

/// The whole of a thing with a rim, brought to a width in units when one is given.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Whole {
    /// The thing.
    pub fit: Spot,
    /// The rim on each side, as a share of the thing's width.
    pub rim: f64,
    /// The picture's width in page units; as large as on the screen when absent.
    pub wide: Option<u32>,
}

/// A box in which the point `point` of the thing `at` lies at `put`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// The thing.
    pub at: Spot,
    /// The point of it, as shares of its width and height; a text's counts from its own start.
    pub point: At,
    /// Where that point lies, in app units from the box's upper left corner.
    pub put: At,
    /// Width and height: page units for a picture, app units for a scene's box.
    pub size: [u32; 2],
    /// What it leaves out, when it shows two parts of one panel.
    #[serde(default)]
    pub split: Option<Split>,
    /// All three for Arabic; without them the box is mirrored when its thing lies on the desk.
    pub rtl: Option<Anchor>,
    /// The same for any one language by its name, where its words end elsewhere, or for it in one look: "fr evening".
    #[serde(default)]
    pub own: BTreeMap<String, Anchor>,
}

/// Two parts of one panel side by side, or one under the other: the picture runs over `of` app units, and between its left
/// part and what is left of its size for the right one lies the page's ground.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Split {
    /// The left part's width in app units, or the upper part's height.
    pub left: f64,
    /// From the left part's left end to the right part's right end, in app units, or from the upper edge to the lower.
    pub of: f64,
    /// The parts lie one under the other.
    #[serde(default)]
    pub down: bool,
    /// Its inner edges go over into the ground over so many page units, where the gap between two words has no room for as
    /// many as at the page's own edges.
    pub fade: Option<f64>,
}

/// A point of a thing and its place in a box, as `Page` has them.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// The point.
    pub point: At,
    /// Its place.
    pub put: At,
    /// What the box leaves out.
    #[serde(default)]
    pub split: Option<Split>,
}

impl Crop {
    /// The thing it goes by.
    pub fn spot(&self) -> &Spot {
        match self {
            Self::Fit(f) => &f.fit,
            Self::Page(p) => &p.at,
        }
    }
}

impl Page {
    /// Its places of their own, for Arabic and for the languages that it names.
    pub fn owns(&self) -> impl Iterator<Item = &Anchor> {
        self.rtl.iter().chain(self.own.values())
    }

    /// The point and its place in this box, which is `wide` app units wide, as `reads` has it.
    pub fn place(&self, wide: f64, reads: Reads) -> Anchor {
        let (point, put, split) = (self.point, self.put, self.split);
        let Reads { lang, look, rtl } = reads;
        let own = self.own.get(&format!("{lang} {look}"));
        let own = own.or_else(|| self.own.get(lang)).copied();
        match own.or(self.rtl.filter(|_| rtl)) {
            Some(own) => own,
            None if rtl && self.at.on_desk() => Anchor {
                point: self.at.turned(point),
                put: [wide - put[0], put[1]],
                split,
            },
            _ => Anchor { point, put, split },
        }
    }
}
