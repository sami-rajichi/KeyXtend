//! The list sub-pages' words (P13): a row's Remove for readers, the endings' count, the picks Add (n) left out, a
//! feature's hint and a feature starting again. Digits stay Western.

use super::compose::clean;
use super::keys::{
    SET_ENDINGS, SET_FEATURE, SET_FULL_VAR, SET_LEFT_FULL, SET_LEFT_OUT, SET_MODULE_VAR,
    SET_MOST_VAR, SET_NAME_VAR, SET_PICKS_VAR, SET_REMOVE_ITEM, SET_STARTING,
};
use super::{I18n, join};

impl I18n {
    /// Remove on the row of `item`, as readers hear it.
    #[must_use]
    pub fn set_remove_item(&self, item: &str) -> String {
        self.with(SET_REMOVE_ITEM, [(SET_NAME_VAR, item.to_owned())])
    }

    /// The endings' count note: `n` of `most` at most.
    #[must_use]
    pub fn set_endings(&self, n: usize, most: usize) -> String {
        let mut args = self.count_args(n);
        let most = u64::try_from(most).map_or(u128::MAX, u128::from);
        args.set(SET_MOST_VAR, self.grouped(most));
        self.format(SET_ENDINGS, Some(&args))
    }

    /// The note that Add (n) left out `n` picks while it added others, naming `first`, the first.
    #[must_use]
    pub fn set_left_out(&self, n: usize, first: &str) -> String {
        let mut args = self.count_args(n);
        args.set(SET_NAME_VAR, clean(first));
        self.format(SET_LEFT_OUT, Some(&args))
    }

    /// The note that the owner's check refused `n` picks, naming `first`, before the list was full, as `full` says.
    #[must_use]
    pub fn set_left_full(&self, n: usize, first: &str, full: String) -> String {
        let picks = self.set_left_out(n, first);
        self.with(
            SET_LEFT_FULL,
            [(SET_PICKS_VAR, picks), (SET_FULL_VAR, full)],
        )
    }

    /// The hint of the feature whose module is `id`, if it has one.
    #[must_use]
    pub fn set_feature(&self, id: &str) -> Option<String> {
        self.find(&join(SET_FEATURE, id), None)
    }

    /// A feature's note that `module`, by its name, is starting again.
    #[must_use]
    pub fn set_starting(&self, module: &str) -> String {
        self.with(SET_STARTING, [(SET_MODULE_VAR, module.to_owned())])
    }
}
