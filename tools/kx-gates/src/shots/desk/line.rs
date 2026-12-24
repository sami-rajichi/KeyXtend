//! A line of text one can mark up: where each character starts, and what is chosen in it.

use kx_module_api::ports::{Point, Rect};

use crate::shots::area;

/// Where the characters of `part` stand in `text`; none when they do not.
pub fn within(text: &str, part: &str) -> Option<(usize, usize)> {
    let (before, _) = text.split_once(part)?;
    let from = before.chars().count();
    Some((from, from + part.chars().count()))
}

/// The line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The characters from its second word to the last letter, without the full stop.
    span: Option<(usize, usize)>,
    /// How far from the line's start each character begins, and the last one ends.
    edges: Vec<i32>,
    /// The line runs from the right.
    rtl: bool,
    /// Where marking up began and where it is now, as character edges.
    marked: Option<(usize, usize)>,
}

impl Line {
    /// The line `text`, whose characters begin at `edges` pixels from its start.
    pub fn new(text: &str, edges: Vec<i32>, rtl: bool) -> Self {
        let from = text.chars().position(char::is_whitespace);
        let letters = text.trim_end_matches(|c: char| !c.is_alphanumeric());
        let to = letters.chars().count();
        Self {
            span: from
                .map(|space| (space + 1, to))
                .filter(|(from, to)| from < to),
            edges,
            rtl,
            marked: None,
        }
    }

    /// Its characters from the second word to the last letter; none for a single word.
    pub fn span(&self) -> Option<(usize, usize)> {
        self.span
    }

    /// All its characters.
    pub fn all(&self) -> (usize, usize) {
        (0, self.edges.len().saturating_sub(1))
    }

    /// Has the characters `part` chosen from the start.
    pub fn mark(&mut self, part: (usize, usize)) {
        self.marked = Some(part);
    }

    /// The characters chosen, from the earlier edge to the later.
    pub fn chosen(&self) -> Option<(usize, usize)> {
        let (a, b) = self.marked?;
        (a != b).then(|| (a.min(b), a.max(b)))
    }

    /// The box of the characters `part` in the line's box `text`.
    pub fn part(&self, text: Rect, (from, to): (usize, usize)) -> Rect {
        let edge = |n: usize| self.edges.get(n).copied().unwrap_or(text.w);
        let (a, b) = (edge(from), edge(to));
        let x = if self.rtl { text.w - b } else { a };
        area::rect(text.x + x, text.y, b - a, text.h)
    }

    /// The character edge nearest to `p` in the line's box `text`.
    fn edge_at(&self, text: Rect, p: Point) -> usize {
        let far = p.x - text.x;
        let far = if self.rtl { text.w - far } else { far };
        let near = |(_, e): &(usize, &i32)| (**e - far).abs();
        self.edges
            .iter()
            .enumerate()
            .min_by_key(near)
            .map_or(0, |(n, _)| n)
    }

    /// Marking up begins at `p`, or with `on` goes on from where it last began.
    pub(super) fn begin(&mut self, text: Rect, p: Point, on: bool) {
        let at = self.edge_at(text, p);
        let from = self.marked.filter(|_| on).map_or(at, |(from, _)| from);
        self.marked = Some((from, at));
    }

    /// Marking up reaches `p`, but never past the last letter: so the pointer may stand beside the full stop and cover
    /// neither.
    pub(super) fn reach(&mut self, text: Rect, p: Point) {
        let last = self.span.map_or(usize::MAX, |(_, to)| to);
        let at = self.edge_at(text, p).min(last);
        if let Some((_, to)) = self.marked.as_mut() {
            *to = at;
        }
    }

    /// Nothing is chosen any more.
    pub(super) fn clear(&mut self) {
        self.marked = None;
    }
}
