//! The tick order of a sub-page's tiles, as Arrange shortcuts uses it (edge 10): a click ticks a tile and numbers it,
//! a second click unticks it and the later ones move up; ticks made on other pages keep their order, and Save order
//! dims while nothing is ticked.

use kx_module_api::ports::arrange;

/// The ticked ids, in the order they were ticked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticks<T>(Vec<T>);

impl<T> Default for Ticks<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Clone + PartialEq> Ticks<T> {
    /// Ticks `id`, or unticks it when ticked; true when it is ticked now.
    pub fn click(&mut self, id: T) -> bool {
        if let Some(at) = self.0.iter().position(|t| *t == id) {
            self.0.remove(at);
            return false;
        }
        self.0.push(id);
        true
    }

    /// `id`'s number, from 1 in tick order; `None` when it is not ticked.
    #[must_use]
    pub fn number(&self, id: &T) -> Option<usize> {
        self.0.iter().position(|t| t == id).map(|at| at + 1)
    }

    /// How many are ticked, which Save order shows.
    #[must_use]
    pub fn count(&self) -> usize {
        self.0.len()
    }

    /// True when Save order may act: something is ticked.
    #[must_use]
    pub fn can_save(&self) -> bool {
        !self.0.is_empty()
    }

    /// Drops every tick, as Clear does.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The ticked ids, in tick order.
    #[must_use]
    pub fn ticked(&self) -> &[T] {
        &self.0
    }

    /// `pages` after Save order: the ticked first in tick order, the rest after in their order, flowed into pages of
    /// the old lengths.
    #[must_use]
    pub fn arrange(&self, pages: &[Vec<T>]) -> Vec<Vec<T>> {
        arrange(pages, &self.0)
    }
}
