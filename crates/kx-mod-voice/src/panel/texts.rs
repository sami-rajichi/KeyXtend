//! Compare's set texts (Compare texts design, decisions 1, 2 and 4): how many the ui has in the list's language, the
//! one picked, first the one that language has not read yet, a tap that picks another while no run is open, and
//! whether a model on this PC that knows the language is still to download.

use kx_module_api::ports::{ModelState, VoiceTab};

use super::{Choice, Page, Panel};
use crate::models::table;
use crate::view::Facts;

impl Panel {
    /// The set texts the ui has in `facts`' language; 0 for none, which speaks freely.
    pub(crate) fn text_count(&self, facts: &Facts<'_>) -> u8 {
        let told = self.sets.iter().find(|s| s.lang == facts.iso());
        told.map_or(0, |s| s.count)
    }

    /// The picked set text's place, the run's while it records; at first the first one `facts`' language has no
    /// results for, else the first. `None` for a language with no set text.
    pub(crate) fn text_pick(&mut self, facts: &Facts<'_>) -> Option<u8> {
        let count = self.text_count(facts);
        if count == 0 {
            return None;
        }
        if self.compare.recording() {
            return self.compare.plan().map(|p| p.text);
        }
        let read = facts.scores.read(facts.iso());
        let unread = || (0..count).find(|n| !read.contains(n)).unwrap_or_default();
        let at = (self.picks.text.filter(|t| *t < count)).unwrap_or_else(unread);
        self.picks.text = Some(at);
        Some(at)
    }

    /// A tap on the set text at `at`: it is picked while Compare shows its list, not its Summary, and no run is open.
    pub(super) fn tap_text(&mut self, at: u8, facts: &Facts<'_>) {
        let held = self.list_front();
        let facts = &facts.holding(held.as_ref());
        let shown = self.page == Some(Page::Tab(VoiceTab::Compare)) && self.summary.is_none();
        if shown && !self.run_open() && at < self.text_count(facts) {
            self.picks.text = Some(at);
        }
    }

    /// The place a Start on the set text at `at` with words `set` keeps: `at` while it is in the list, 0 for a language
    /// with none; `None` for a place the list does not hold, or no words at a text's place, which would give no count.
    pub(super) fn text_start(&self, set: &str, at: u8, facts: &Facts<'_>) -> Option<u8> {
        match self.text_count(facts) {
            0 => (at == 0).then_some(0),
            count => (at < count && !set.trim().is_empty()).then_some(at),
        }
    }

    /// A model of the table that knows `facts`' language would fit this PC but is not downloaded.
    pub(crate) fn missing(&self, facts: &Facts<'_>) -> bool {
        let Ok(table) = table() else {
            return false;
        };
        let rows = table.order(facts.iso()).rows.into_iter();
        let state = |id: &String| self.state_of(&Choice::Row(id.clone()), facts);
        rows.map(|r| state(&r.id))
            .any(|s| s == Some(ModelState::Missing))
    }
}
