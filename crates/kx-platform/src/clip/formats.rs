//! Which of a copy's formats are read, pure over the system's numbers for them, so every adapter that names its formats
//! shares the choice.

use super::{Kind, Want};
use kx_module_api::ports::ImageCodec;

/// The system's names for each kind's formats, the first tried first.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// Lists of files.
    pub files: &'a [String],
    /// HTML.
    pub html: &'a [String],
    /// RTF.
    pub rtf: &'a [String],
    /// Plain text.
    pub text: &'a [String],
    /// PNG pictures.
    pub png: &'a [String],
}

/// A kind with its formats, the first tried first.
type Row = (Kind, Vec<u32>);

/// The kinds we keep, the richest first, each by its formats.
#[derive(Clone, Debug)]
pub struct Formats {
    files: Vec<u32>,
    rows: Vec<Row>,
}

impl Formats {
    /// The formats of `names`, each numbered by `number`; `None` when one has no number.
    pub fn of(names: &Names<'_>, number: impl Fn(&str) -> Option<u32>) -> Option<Self> {
        let all = |names: &[String]| {
            let each = names.iter().map(|n| number(n));
            each.collect::<Option<Vec<u32>>>()
        };
        let rows = vec![
            (Kind::Html, all(names.html)?),
            (Kind::Rtf, all(names.rtf)?),
            (Kind::Text, all(names.text)?),
            (Kind::Image(ImageCodec::Png), all(names.png)?),
        ];
        Some(Self {
            files: all(names.files)?,
            rows,
        })
    }

    /// The format to read a text from in a copy offering `held`.
    #[must_use]
    pub fn text(&self, held: &[u32]) -> Option<u32> {
        let (_, ids) = self.rows.iter().find(|(kind, _)| *kind == Kind::Text)?;
        first(ids, held)
    }

    /// The parts to read from a copy offering `held`. A list of files goes alone, as file managers put their names or
    /// paths beside it as text.
    #[must_use]
    pub fn pick(&self, held: &[u32]) -> Vec<Want> {
        if let Some(format) = first(&self.files, held) {
            return vec![Want {
                kind: Kind::Files,
                format,
            }];
        }
        let want = |(kind, ids): &Row| {
            first(ids, held).map(|format| Want {
                kind: *kind,
                format,
            })
        };
        self.rows.iter().filter_map(want).collect()
    }
}

/// The first of `ids` that `held` has.
fn first(ids: &[u32], held: &[u32]) -> Option<u32> {
    ids.iter().copied().find(|id| held.contains(id))
}

#[cfg(test)]
mod tests;
