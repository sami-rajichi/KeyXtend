//! A part of a page between `{{ @when name }}` and `{{ @end }}`, which the page holds only while its switch is on. It is
//! read and checked all the same, so turning the switch on brings no surprise.

use super::super::holes::{self, Hole};
use super::{Template, Writer};

/// The part at hand.
pub(super) struct Open {
    /// Where it starts, as a fault names it, and in the page.
    at: String,
    from: usize,
    /// It stays in the page.
    on: bool,
    /// How many elements are around it, and how many ids stood before it.
    depth: usize,
    ids: usize,
}

impl Writer<'_> {
    /// Starts or ends a part if `words`, at `at`, are its mark; says whether they were.
    pub(super) fn part(&mut self, at: &str, words: &str) -> bool {
        match holes::alone(words) {
            Some(Hole::When(name)) => self.starts(at, &name),
            Some(Hole::End) => self.ends(at),
            _ => return false,
        }
        true
    }

    /// Starts the part `name`.
    fn starts(&mut self, at: &str, name: &str) {
        if self.part.is_some() {
            return self.faults.add(at, "a part may not stand inside another");
        }
        let on = self.from.facts.on(name);
        if on.is_none() {
            self.faults.add(at, format!("no part is named {name}"));
        }
        self.part = Some(Open {
            at: at.to_owned(),
            from: self.out.len(),
            on: on.unwrap_or(true),
            depth: self.open.len(),
            ids: self.ids.len(),
        });
    }

    /// Ends the part at hand, and takes it out of the page while its switch is off.
    fn ends(&mut self, at: &str) {
        let Some(part) = self.part.take() else {
            return self.faults.add(at, "this @end ends no part");
        };
        if self.open.len() != part.depth {
            self.crosses(at);
        }
        if self.ids.len() != part.ids {
            let why = "a part gives an id, which others could name while it is off";
            self.faults.add(at, why);
        }
        if !part.on {
            self.out.truncate(part.from);
        }
    }

    /// Refuses a part whose own element was just closed at `at`.
    pub(super) fn part_holds(&mut self, at: &str) {
        let depth = self.part.as_ref().map(|p| p.depth);
        if depth.is_some_and(|d| self.open.len() < d) {
            self.part = None;
            self.crosses(at);
        }
    }

    fn crosses(&mut self, at: &str) {
        self.faults
            .add(at, "a part ends in another element than it starts");
    }

    /// Writes every piece of the page `page`, in which each part must end.
    pub(super) fn page(&mut self, page: &Template) {
        page.tokens.iter().for_each(|t| self.token(page, t));
        if let Some(part) = self.part.take() {
            self.faults.add(part.at, "this part never ends");
        }
    }
}
