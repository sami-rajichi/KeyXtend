//! The keyboard parts' words (P13): Keyboard parts' switches, the preview's room for word chips and its sample words,
//! a ticked tile for readers, and a size button's tip. Digits stay Western.

use super::compose::COUNT_VAR;
use super::keys::{
    SET_ARRANGE_TICKED, SET_JOIN, SET_NAME_VAR, SET_NUMBER_VAR, SET_PART_HINT, SET_PARTS,
    SET_PARTS_ROOM, SET_PARTS_WORDS, SET_SAVE_ORDER, SIZE_TIP, TIP_NAME_VAR, TIP_SIZE_VAR,
};
use super::{I18n, join};
use kx_module_api::page::Unit;
use toml::Value;

/// What an id's underscore reads as in a message's name.
const UNDERSCORE: char = '_';

impl I18n {
    /// Keyboard parts' switch `id`, a top-bar part or the side block's key: its name and hint.
    #[must_use]
    pub fn set_part(&self, id: &str) -> (String, String) {
        let name = join(SET_PARTS, &id.replace(UNDERSCORE, SET_JOIN));
        (
            self.text(&name),
            self.text(&format!("{name}{SET_PART_HINT}")),
        )
    }

    /// The preview's room for `n` word chips.
    #[must_use]
    pub fn set_room(&self, n: usize) -> String {
        self.counted(SET_PARTS_ROOM, n)
    }

    /// The words the preview's chips show, in order.
    #[must_use]
    pub fn set_words(&self) -> Vec<String> {
        let words = self.text(SET_PARTS_WORDS);
        words.split_whitespace().map(str::to_owned).collect()
    }

    /// Arrange shortcuts' Save order with its `n` ticks.
    #[must_use]
    pub fn set_save_order(&self, n: usize) -> String {
        self.with(SET_SAVE_ORDER, [(COUNT_VAR, n.to_string())])
    }

    /// Tile `name` ticked as `number`, as readers hear it.
    #[must_use]
    pub fn set_ticked(&self, name: &str, number: usize) -> String {
        let args = [
            (SET_NAME_VAR, name.to_owned()),
            (SET_NUMBER_VAR, number.to_string()),
        ];
        self.with(SET_ARRANGE_TICKED, args)
    }

    /// Size button `name`'s tip with `size`, the size it gives or the size now, read as a percent.
    #[must_use]
    pub fn size_tip(&self, name: &str, size: f64) -> String {
        let size = self.set_value(Unit::FactorAsPercent, &Value::Float(size), false);
        self.with(
            SIZE_TIP,
            [(TIP_NAME_VAR, name.to_owned()), (TIP_SIZE_VAR, size)],
        )
    }
}
