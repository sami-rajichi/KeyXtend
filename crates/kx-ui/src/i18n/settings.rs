//! The Settings window's worded parts (P13): a row's name, hint and choice names, a section's name, a value in its unit,
//! a range, and a note naming a row, a module or a folder. Digits stay Western, with the language's decimal and group marks.

use super::compose::{COUNT_VAR, FORM_VAR, FRACTION_FORM, form};
use super::keys::{
    SET_ASIDE, SET_CHORD_JOIN, SET_CHORD_LEAD, SET_CHORD_SAID, SET_FOLDER, SET_FOLDER_VAR,
    SET_HEADER, SET_HIGH_VAR, SET_HINT, SET_JOIN, SET_KEYS_VAR, SET_LEAD_VAR, SET_LINE,
    SET_LOW_VAR, SET_MARK_VAR, SET_MODULE_VAR, SET_NEVER, SET_RANGE, SET_ROW, SET_ROW_VAR,
    SET_SECTION, SET_SECTION_VAR, SET_UNIT, SET_WAITS, SET_WAITS_OFF,
};
use super::{I18n, join};
use fluent_bundle::{FluentArgs, FluentValue};
use kx_module_api::page::{Section, Unit, milli};
use serde::Serialize;
use toml::Value;

/// A value as its unit shows it.
#[derive(Clone, Debug, PartialEq)]
enum Shown {
    /// A 0 that means never.
    Never,
    /// A number with no unit.
    Bare(String),
    /// A number in the unit text `key`, with its plural form.
    In {
        key: String,
        count: String,
        form: FluentValue<'static>,
    },
}

/// `name` as its serde name, as a section's or an act's id: `"look"`.
#[must_use]
pub fn spelled<T: Serialize>(name: T) -> String {
    let value = serde_json::to_value(name).ok();
    value
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The message of the row keyed `key` in `section`, as `set-keyboard-repeat-delay-ms`.
#[must_use]
pub fn row_key(section: Section, key: &str) -> String {
    let key = key.replace('_', SET_JOIN);
    format!("{SET_ROW}{}{SET_JOIN}{key}", spelled(section))
}

/// The message of the note under the row keyed `key` in `section`, as `set-look-mode.aside`.
#[must_use]
pub fn aside_key(section: Section, key: &str) -> String {
    format!("{}{SET_ASIDE}", row_key(section, key))
}

/// The line under choice `id`'s card on the row keyed `key` in `section`, as `set-look-theme.native-line`.
#[must_use]
pub fn line_key(section: Section, key: &str, id: &str) -> String {
    join(&row_key(section, key), &format!("{id}{SET_LINE}"))
}

impl I18n {
    /// The name of the row keyed `key` in `section`.
    #[must_use]
    pub fn set_name(&self, section: Section, key: &str) -> String {
        self.text(&row_key(section, key))
    }

    /// The hint of the row keyed `key` in `section`.
    #[must_use]
    pub fn set_hint(&self, section: Section, key: &str) -> String {
        self.text(&format!("{}{SET_HINT}", row_key(section, key)))
    }

    /// The note under the row keyed `key` in `section`, if it has one.
    #[must_use]
    pub fn set_aside(&self, section: Section, key: &str) -> Option<String> {
        self.find(&aside_key(section, key), None)
    }

    /// The line under choice `id`'s card on the row keyed `key` in `section`, if it has one.
    #[must_use]
    pub fn set_line(&self, section: Section, key: &str, id: &str) -> Option<String> {
        self.find(&line_key(section, key, id), None)
    }

    /// The name of choice or flag `id` on the row keyed `key` in `section`; `id` itself when it has none.
    #[must_use]
    pub fn set_choice(&self, section: Section, key: &str, id: &str) -> String {
        self.name_of(&row_key(section, key), id)
    }

    /// The name of choice `id` on the row keyed `key` in `section`, quoting `mark`, the value it stands for.
    #[must_use]
    pub fn set_mark(&self, section: Section, key: &str, id: &str, mark: &str) -> String {
        let mut args = FluentArgs::new();
        args.set(SET_MARK_VAR, mark.to_owned());
        let found = self.find(&join(&row_key(section, key), id), Some(&args));
        found.unwrap_or_else(|| id.to_owned())
    }

    /// The name of `section`.
    #[must_use]
    pub fn set_section(&self, section: Section) -> String {
        self.name_of(SET_SECTION, &spelled(section))
    }

    /// Text `key` naming row `row`, as a stepper's minus or a tie's note.
    #[must_use]
    pub fn set_about(&self, key: &str, row: &str) -> String {
        self.with(key, [(SET_ROW_VAR, row.to_owned())])
    }

    /// The window header's line, naming `section`, the section shown.
    #[must_use]
    pub fn set_header(&self, section: &str) -> String {
        self.with(SET_HEADER, [(SET_SECTION_VAR, section.to_owned())])
    }

    /// A feature's note that it waits for `module`, by its name.
    #[must_use]
    pub fn set_waits(&self, module: &str) -> String {
        self.with(SET_WAITS, [(SET_MODULE_VAR, module.to_owned())])
    }

    /// A feature's note that it waits for `module`, by its name, which the user switched off and should switch on.
    #[must_use]
    pub fn set_waits_off(&self, module: &str) -> String {
        self.with(SET_WAITS_OFF, [(SET_MODULE_VAR, module.to_owned())])
    }

    /// A row's note that the folder named `folder` did not open.
    #[must_use]
    pub fn set_folder(&self, folder: &str) -> String {
        self.with(SET_FOLDER, [(SET_FOLDER_VAR, folder.to_owned())])
    }

    /// What readers hear of a shortcut example: its lead word, then `keys`, each name joined as readers hear it.
    #[must_use]
    pub fn set_chord(&self, keys: &[String]) -> String {
        let (lead, keys) = (
            self.text(SET_CHORD_LEAD),
            keys.join(&self.text(SET_CHORD_JOIN)),
        );
        self.with(SET_CHORD_SAID, [(SET_LEAD_VAR, lead), (SET_KEYS_VAR, keys)])
    }

    /// `value` in `unit`; with `never`, a 0 reads as Never.
    #[must_use]
    pub fn set_value(&self, unit: Unit, value: &Value, never: bool) -> String {
        self.worded(&self.shown(unit, value, never))
    }

    /// The range from `low` to `high` in `unit`: the low end bare when both ends read in the same unit.
    #[must_use]
    pub fn set_range(&self, unit: Unit, low: &Value, high: &Value, never: bool) -> String {
        let (low, high) = (self.shown(unit, low, never), self.shown(unit, high, never));
        let low = match (&low, &high) {
            (Shown::In { key, count, .. }, Shown::In { key: same, .. }) if key == same => {
                count.clone()
            }
            _ => self.worded(&low),
        };
        let high = self.worded(&high);
        self.with(SET_RANGE, [(SET_LOW_VAR, low), (SET_HIGH_VAR, high)])
    }

    /// `shown` in words.
    fn worded(&self, shown: &Shown) -> String {
        match shown {
            Shown::Never => self.text(SET_NEVER),
            Shown::Bare(n) => n.clone(),
            Shown::In { key, count, form } => {
                let mut args = FluentArgs::new();
                args.set(COUNT_VAR, count.clone());
                args.set(FORM_VAR, form.clone());
                self.format(key, Some(&args))
            }
        }
    }

    /// `value` as `unit` shows it; a value below 0 or not a number reads as 0.
    fn shown(&self, unit: Unit, value: &Value, never: bool) -> Shown {
        let m = milli(value).unwrap_or_default();
        if never && m == 0 {
            return Shown::Never;
        }
        let shown = unit.shown(m);
        let count = self.digits(&shown.digits);
        let Some(name) = shown.unit else {
            return Shown::Bare(count);
        };
        let whole = shown.plural.and_then(|n| usize::try_from(n).ok());
        Shown::In {
            key: join(SET_UNIT, name),
            count,
            form: whole.map_or_else(|| FluentValue::from(FRACTION_FORM), form),
        }
    }
}
