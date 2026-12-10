//! The repair each read of `[layouts]` makes (edge case 18): a bad short name drops alone and is named by its code,
//! so the kernel never resets the others, and each kept one loses its hidden marks (ADR-0022 decision 3).

use std::collections::BTreeSet;

use kx_module_api::caret::graphemes;
use kx_module_api::clean;
use kx_module_api::ports::{BlobName, fits_iso};

use super::{LayoutsSettings, MAX_SHORT_LETTERS, SHORT};

impl LayoutsSettings {
    /// Cleans each short name of its hidden marks, then drops each entry whose key is no code `fits_iso` takes or
    /// whose name is blank or too long. Names each dropped one as `short.<code>`, or `short` for a key too odd to name,
    /// never by its name, which is the user's setting.
    pub fn drop_bad(&mut self) -> Vec<String> {
        let mut dropped = BTreeSet::new();
        self.short.retain(|code, name| {
            *name = clean(name);
            let good = fits_iso(code) && fits(name);
            if !good {
                dropped.insert(named(code));
            }
            good
        });
        dropped.into_iter().collect()
    }
}

/// True when `name` shows on the language key: not blank, and at most `MAX_SHORT_LETTERS` letters, a letter's
/// harakat, shadda or superscript alef counting with it.
fn fits(name: &str) -> bool {
    !name.trim().is_empty() && graphemes(name) <= MAX_SHORT_LETTERS
}

/// `short.<code>` when `code` is plain enough to log, else `short` alone.
fn named(code: &str) -> String {
    if BlobName::new(code).is_ok() {
        format!("{SHORT}.{code}")
    } else {
        SHORT.to_owned()
    }
}

#[cfg(test)]
mod tests;
