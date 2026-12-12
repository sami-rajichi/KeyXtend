//! Compare's set texts on the hub: the list's language's texts with their kind titles, the picked one's words and
//! place that Start hands the module, and how many texts each UI language has, told with the rows.

use super::super::Hub;
use crate::i18n::{LANGS, SetText};
use crate::{I18n, spoken};
use kx_module_api::Redacted;
use kx_module_api::ports::{CompareSheet, SetTexts, VoiceAct, VoiceClick, VoicePage, VoiceSheet};

impl Hub {
    /// Compare's set texts in the list's language (`VoicePanel.lang`) while `page` shows one picked, else none, as for
    /// a language the UI has no text for. The panel's own words may be in another language.
    pub(super) fn set_texts(&self, page: &VoicePage) -> Vec<SetText> {
        let panel = page.panel.as_ref().filter(|_| picked(page).is_some());
        let Some(lang) = panel.and_then(|p| spoken(&p.lang.iso)) else {
            return Vec::new();
        };
        let shown = self.i18n();
        if shown.lang().tag == lang.tag {
            shown.voice_reads()
        } else {
            I18n::new(lang, self.host).voice_reads()
        }
    }

    /// Start on the shown page: the picked text's words in the list's language with its place, or no words at the
    /// first place when the page shows none, so the module compares what the user saw.
    pub(super) fn set_start(&self) -> VoiceClick {
        let page = self.voice().page.clone();
        let at = page.as_deref().and_then(picked);
        let set = page
            .as_deref()
            .zip(at)
            .and_then(|(p, at)| self.set_texts(p).into_iter().nth(usize::from(at)));
        VoiceClick::Compare {
            set: Redacted::new(set.map(|s| s.text).unwrap_or_default()),
            at: at.unwrap_or_default(),
        }
    }

    /// Tells the module how many set texts each UI language has, on the view of `round`; it picks only among them.
    /// They are counted at the first call only, as the files never change while the app runs.
    pub(super) fn voice_texts(&self, round: u32) {
        let count = |n: usize| u8::try_from(n).unwrap_or(u8::MAX);
        let sets = self.voice.sets.get_or_init(|| {
            let each = LANGS.iter().map(|lang| SetTexts {
                lang: lang.tag.to_owned(),
                count: count(I18n::new(lang, self.host).voice_reads().len()),
            });
            each.collect()
        });
        let click = VoiceClick::Texts(sets.clone());
        self.voice_send(&VoiceAct { round, click });
    }
}

/// The set text's place `page` shows on Compare's first page, if it shows one.
pub(super) fn picked(page: &VoicePage) -> Option<u8> {
    match page.panel.as_ref().map(|p| &p.sheet) {
        Some(VoiceSheet::Compare(CompareSheet::Ready { text, .. })) => *text,
        _ => None,
    }
}
