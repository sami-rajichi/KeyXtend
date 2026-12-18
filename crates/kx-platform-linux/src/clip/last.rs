//! The copy told last, as marks of its parts alone. When an app closes, GNOME keeps its copy on the clipboard, but in
//! one kind only, so a copy that holds some of the last one's parts and nothing else is that same copy.

use kx_module_api::ports::{ClipNote, ClipPart};
use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::mem::discriminant;

/// The marks of the last copy's parts, keyed afresh each run, so they tell nothing of its content.
#[derive(Default)]
pub(super) struct Last {
    key: RandomState,
    marks: Vec<u64>,
}

impl Last {
    /// True when `parts` are some of the last copy's, but not all; any other copy becomes the last.
    pub(super) fn holds(&mut self, parts: &[ClipPart]) -> bool {
        let marks: Vec<u64> = parts.iter().map(|p| self.mark(p)).collect();
        let fewer = !marks.is_empty() && marks.len() < self.marks.len();
        if fewer && marks.iter().all(|m| self.marks.contains(m)) {
            return true;
        }
        self.marks = marks;
        false
    }

    /// True when `note` tells the last copy again in fewer kinds, as GNOME keeps one after its app closed. A clear comes
    /// with that and a missed copy tells nothing, so neither makes the next one new; an unread copy does.
    pub(super) fn again(&mut self, note: &ClipNote) -> bool {
        match note {
            ClipNote::Copied { parts, .. } => return self.holds(parts),
            ClipNote::Cleared { .. } | ClipNote::Busy => {}
            ClipNote::Ours | ClipNote::Marked { .. } | ClipNote::TooBig { .. } => self.forget(),
        }
        false
    }

    /// Something else came between, so the next copy is a new one.
    pub(super) fn forget(&mut self) {
        self.marks.clear();
    }

    /// The mark of `part`: its kind and its content.
    fn mark(&self, part: &ClipPart) -> u64 {
        let mut hash = self.key.build_hasher();
        discriminant(part).hash(&mut hash);
        match part {
            ClipPart::Text(text) => text.expose().hash(&mut hash),
            ClipPart::Html(bytes) | ClipPart::Rtf(bytes) | ClipPart::Image { bytes, .. } => {
                bytes.expose().hash(&mut hash);
            }
            ClipPart::Files(paths) => paths.expose().hash(&mut hash),
        }
        hash.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::Redacted;

    fn text(text: &str) -> ClipPart {
        ClipPart::Text(Redacted::new(text.to_owned()))
    }

    fn html(html: &str) -> ClipPart {
        ClipPart::Html(Redacted::new(html.as_bytes().to_vec()))
    }

    #[test]
    fn a_copy_kept_on_in_fewer_kinds_is_the_same_copy_however_often() {
        let mut last = Last::default();
        assert!(!last.holds(&[html("<b>a</b>"), text("a")]), "new");
        assert!(last.holds(&[text("a")]));
        assert!(last.holds(&[text("a")]), "and again");
    }

    #[test]
    fn the_same_copy_again_another_text_or_one_more_kind_is_new() {
        let mut last = Last::default();
        let rich = [html("<b>a</b>"), text("a")];
        assert!(!last.holds(&rich));
        assert!(!last.holds(&rich), "a copy made again is told again");
        assert!(!last.holds(&[text("b")]), "another text");
        assert!(!last.holds(&[text("b"), html("b")]), "one more kind");
        assert!(!last.holds(&[html("a")]), "another kind of the same text");
    }

    #[test]
    fn after_something_else_came_between_the_same_text_is_new() {
        let mut last = Last::default();
        assert!(!last.holds(&[html("a"), text("a")]));
        last.forget();
        assert!(!last.holds(&[text("a")]));
    }

    #[test]
    fn a_note_tells_the_last_copy_again_only_in_fewer_kinds_with_no_unread_copy_between() {
        let mut last = Last::default();
        let copy = |parts: Vec<ClipPart>| ClipNote::Copied { parts, app: None };
        assert!(!last.again(&copy(vec![html("a"), text("a")])));
        assert!(
            !last.again(&ClipNote::Cleared { app: None }),
            "a clear keeps the last"
        );
        assert!(last.again(&copy(vec![text("a")])));
        assert!(!last.again(&ClipNote::Ours));
        assert!(
            !last.again(&copy(vec![text("a")])),
            "an unread copy came between"
        );
    }

    #[test]
    fn a_copy_with_no_part_is_never_the_last_one() {
        let mut last = Last::default();
        assert!(!last.holds(&[text("a"), html("a")]));
        assert!(!last.holds(&[]));
    }
}
