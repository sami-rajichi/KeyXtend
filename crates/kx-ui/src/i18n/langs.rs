//! Translate into's words (P13): a target language's name by its code from the selection helper's
//! `langs.toml`, and Translate's tip naming it. A code the files do not name has neither.

use super::keys::{SEL_INTO, SEL_LANG_VAR, TARGET, TARGET_IN};
use super::{I18n, join};

impl I18n {
    /// The name of the target language with code `code`, as a Translate into row shows it; `None` for a code not named.
    #[must_use]
    pub fn target(&self, code: &str) -> Option<String> {
        self.find(&join(TARGET, &code.to_ascii_lowercase()), None)
    }

    /// Translate's tip for target `code`, such as "Translate into Arabic"; `None` for a code not named.
    #[must_use]
    pub fn sel_into(&self, code: &str) -> Option<String> {
        let key = join(TARGET_IN, &code.to_ascii_lowercase());
        let name = self.find(&key, None)?;
        Some(self.with(SEL_INTO, [(SEL_LANG_VAR, name)]))
    }
}
