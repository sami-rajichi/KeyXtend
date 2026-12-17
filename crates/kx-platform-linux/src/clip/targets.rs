//! Which targets a copy is read from, pure over their atoms.

use super::Table;
use kx_module_api::ports::ImageCodec;
use kx_platform::clip::{Kind, Want};

/// A kind with its targets' atoms, the first tried first.
type Row = (Kind, Vec<u32>);

/// The kinds we keep, the richest first, each by its targets' atoms.
#[derive(Clone, Debug)]
pub(super) struct Formats {
    files: Vec<u32>,
    rows: Vec<Row>,
}

impl Formats {
    /// The table's targets by `atom`; `None` when one has none.
    pub(super) fn of(t: &Table, atom: impl Fn(&str) -> Option<u32>) -> Option<Self> {
        let all = |names: &[String]| names.iter().map(|n| atom(n)).collect::<Option<Vec<u32>>>();
        let t = &t.targets;
        let rows = vec![
            (Kind::Html, all(&t.html)?),
            (Kind::Rtf, all(&t.rtf)?),
            (Kind::Text, all(&t.text)?),
            (Kind::Image(ImageCodec::Png), all(&t.png)?),
        ];
        Some(Self {
            files: all(&t.files)?,
            rows,
        })
    }

    /// The target to read a text from in a copy offering `held`.
    pub(super) fn text(&self, held: &[u32]) -> Option<u32> {
        let (_, ids) = self.rows.iter().find(|(kind, _)| *kind == Kind::Text)?;
        first(ids, held)
    }

    /// The parts to read from a copy offering `held`. A list of files goes alone, as file managers put their paths
    /// beside it as text.
    pub(super) fn pick(&self, held: &[u32]) -> Vec<Want> {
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
