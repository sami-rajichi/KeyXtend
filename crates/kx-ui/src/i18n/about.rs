//! The About page's words: the version line, a row naming the maker or an address, and a page that did not open.

use super::I18n;
use super::keys::{
    SET_ABOUT_MISSED, SET_ABOUT_SAID, SET_ABOUT_UNRELEASED, SET_ABOUT_VERSION, SET_ADDRESS_VAR,
    SET_HINT, SET_MAKER_VAR, SET_NOTE_VAR, SET_VERSION_VAR,
};
use super::settings::row_key;
use kx_module_api::page::Section;

impl I18n {
    /// The version line for `version`, which says so when no release was made of it.
    #[must_use]
    pub fn about_version(&self, version: &str, unreleased: bool) -> String {
        let key = if unreleased {
            SET_ABOUT_UNRELEASED
        } else {
            SET_ABOUT_VERSION
        };
        self.with(key, [(SET_VERSION_VAR, version.to_owned())])
    }

    /// The `version` line with `note` after it.
    #[must_use]
    pub fn about_said(&self, version: &str, note: &str) -> String {
        let args = [(SET_VERSION_VAR, version), (SET_NOTE_VAR, note)];
        self.with(
            SET_ABOUT_SAID,
            args.map(|(var, text)| (var, text.to_owned())),
        )
    }

    /// The name and hint of the row keyed `key` in `section`, which may say who the `maker` is or its `address`.
    #[must_use]
    pub fn about_row(
        &self,
        section: Section,
        key: &str,
        maker: &str,
        address: &str,
    ) -> (String, String) {
        let row = row_key(section, key);
        let said = |key: &str| {
            let args = [(SET_MAKER_VAR, maker), (SET_ADDRESS_VAR, address)];
            self.with(key, args.map(|(var, text)| (var, text.to_owned())))
        };
        (said(&row), said(&format!("{row}{SET_HINT}")))
    }

    /// That the page at `address` did not open.
    #[must_use]
    pub fn about_missed(&self, address: &str) -> String {
        self.with(SET_ABOUT_MISSED, [(SET_ADDRESS_VAR, address.to_owned())])
    }
}
