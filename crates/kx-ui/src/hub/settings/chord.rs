//! A switch's shortcut example (ADR-0065): the platform's chord as small keycaps, each with the icon and
//! short name the keyboard's bottom row shows on this host, a letter in capitals; readers hear the lead word, then the keys.

use crate::I18n;
use crate::hub::Hub;
use crate::i18n::keys::{COMBO_JOIN, SET_CHORD_LEAD};
use kx_module_api::ports::KeyName;
use kx_theme::Icons;
use serde::Serialize;

/// One keycap: its icon, if it has one, and its short name.
#[derive(Clone, Debug, Serialize)]
struct Cap {
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    label: String,
}

/// The example: the word before it, the sign between its caps, the caps, and what readers hear.
#[derive(Clone, Debug, Serialize)]
pub(super) struct Chord {
    lead: String,
    plus: String,
    caps: Vec<Cap>,
    said: String,
}

impl Hub {
    /// Takes the clipboard-history chord's keys from the app, once; `None` leaves its switch plain. A second chord is a
    /// bug, so it warns and the first stays.
    pub fn set_history_chord(&self, keys: Option<Vec<KeyName>>) {
        let Some(keys) = keys else {
            return;
        };
        if self.window.chord.set(keys).is_err() {
            tracing::warn!("the history chord was handed over twice, so the first stays");
        }
    }

    /// The history chord as Settings shows it in `t`'s words; none until the app gives one.
    pub(super) fn history_chord(&self, t: &I18n) -> Option<Chord> {
        chord(t, &self.themes.icons, self.window.chord.get()?)
    }
}

/// `keys` as the example in `t`'s words, on `t`'s host; `None` without a key.
fn chord(t: &I18n, icons: &Icons, keys: &[KeyName]) -> Option<Chord> {
    if keys.is_empty() {
        return None;
    }
    let caps: Vec<Cap> = keys.iter().map(|k| cap(t, icons, k)).collect();
    let names: Vec<String> = caps.iter().map(|c| c.label.clone()).collect();
    Some(Chord {
        lead: t.text(SET_CHORD_LEAD),
        plus: t.text(COMBO_JOIN),
        said: t.set_chord(&names),
        caps,
    })
}

/// Key `name`'s cap: its icon on `t`'s host, as the keyboard's bottom row draws it, and its printed name.
fn cap(t: &I18n, icons: &Icons, name: &KeyName) -> Cap {
    let icon = icons.at(&t.host().key_icon(name.as_str()));
    Cap {
        icon: icon.map(str::to_owned),
        label: t.printed(name),
    }
}
