//! `[shots.desk.field]`, `[shots.desk.page]` and `[shots.desk.letter]`: a box one types in, a page of text and a letter
//! without a word, in units.

use serde::Deserialize;

/// A box with one line of text and the caret after it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// Its width and height.
    pub size: [f64; 2],
    /// The room before its text.
    pub side: f64,
    /// The room before its caret, and the caret's width.
    pub caret: [f64; 2],
}

/// A page with a heading and lines under it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// Its width and height.
    pub size: [f64; 2],
    /// The room beside its text.
    pub side: f64,
    /// The room over its heading and under it.
    pub head: [f64; 2],
    /// From one line to the next.
    pub step: f64,
    /// How strong the lines are beside the heading.
    pub share: f32,
}

/// A letter that says nothing: grey lines on a sheet.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letter {
    /// Its width and height.
    pub size: [f64; 2],
    /// The room around its lines.
    pub side: f64,
    /// From one line to the next, and how high each is.
    pub step: [f64; 2],
    /// How long each is, as a share of the room for it, from the top and again from the first one; 0 leaves one empty.
    pub lines: Vec<f64>,
    /// How strong they are.
    pub share: f32,
}
