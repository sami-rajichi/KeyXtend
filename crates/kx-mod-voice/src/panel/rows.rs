//! The rows of the shown page: turning pages, ticking (one row, or History's in order), opening a folder, an option's
//! switch and stepper, the answer to the question shown, and whether a click by place saw rows or chips gone since.

use kx_module_api::ports::{BarHint, VoiceAct, VoiceClick, VoiceTab};

use super::{Do, Key, Page, Panel, options};
use crate::VoiceSettings;
use crate::folder::offer;
use crate::view::Facts;

impl Panel {
    /// True for a click by place on a view whose rows or find chips changed since: its round lies outside their last
    /// change and the latest view, wrapping.
    pub(super) fn stale(&self, act: &VoiceAct) -> bool {
        let by_place = matches!(
            act.click,
            VoiceClick::Row(_)
                | VoiceClick::Fetch { .. }
                | VoiceClick::Flip(_)
                | VoiceClick::Step { .. }
                | VoiceClick::Chip(_)
                | VoiceClick::Text(_)
        );
        let (since, latest) = self.rounds;
        by_place && latest.wrapping_sub(act.round) > latest.wrapping_sub(since)
    }

    /// Turns the page, letting go of a held row; the view keeps it within the list.
    pub(super) fn turn(&mut self, back: bool) {
        self.hold = None;
        self.at = if back {
            self.at.saturating_sub(1)
        } else {
            self.at.saturating_add(1)
        };
    }

    /// A row of the shown page: open a folder in the folder list, else tick or untick it; none on Compare while its run
    /// is open, as Start fixed its plan.
    pub(super) fn row(&mut self, at: usize) -> Vec<Do> {
        let compare = self.page == Some(Page::Tab(VoiceTab::Compare));
        let Some(key) = self.shown.get(at).cloned() else {
            return Vec::new();
        };
        if compare && self.compare.busy() {
            return Vec::new();
        }
        let many = compare && self.compare.results().is_empty();
        match key {
            Key::Dir(dir) => return self.open_dir(dir),
            Key::Opt(_) | Key::Plain => {}
            // History's texts, and the models Compare runs, local and cloud.
            Key::Text(_) => self.tick_many(key),
            Key::Model(_) | Key::Cloud { .. } if many => self.tick_many(key),
            Key::Model(_)
            | Key::Device(_)
            | Key::Score(_)
            | Key::Service(_)
            | Key::Cloud { .. } => {
                self.tick_one(key);
            }
        }
        Vec::new()
    }

    /// Ticks `key` alone, or unticks it.
    fn tick_one(&mut self, key: Key) {
        self.ticks = if self.ticks == [key.clone()] {
            Vec::new()
        } else {
            vec![key]
        };
    }

    /// Ticks `key` after the others, or unticks it.
    fn tick_many(&mut self, key: Key) {
        match self.ticks.iter().position(|k| *k == key) {
            Some(at) => drop(self.ticks.remove(at)),
            None => self.ticks.push(key),
        }
    }

    /// The ticked row, on pages that tick one.
    pub(crate) fn ticked(&self) -> Option<&Key> {
        self.ticks.first()
    }

    /// An option's switch on the shown page.
    pub(super) fn flip(&self, at: usize, settings: &VoiceSettings) -> Vec<Do> {
        let opt = self.opt(at);
        let value = opt.and_then(|o| o.flipped(&options::values(settings)));
        opt.zip(value)
            .map(|(o, v)| Do::Set(o.key.as_str(), v))
            .into_iter()
            .collect()
    }

    /// An option's minus or plus on the shown page, where its row is live; the row then stays on screen.
    pub(super) fn step(&mut self, at: usize, up: bool, settings: &VoiceSettings) -> Vec<Do> {
        self.hold = self.shown.get(at).cloned();
        let table = options::values(settings);
        let opt = self
            .opt(at)
            .filter(|o| o.row(&table, None).is_some_and(|r| r.live));
        let value = opt.and_then(|o| o.moved(&table, up));
        opt.zip(value)
            .map(|(o, v)| Do::Set(o.key.as_str(), v))
            .into_iter()
            .collect()
    }

    /// The option of the shown page's row `at`.
    fn opt(&self, at: usize) -> Option<&'static options::Opt> {
        match self.shown.get(at) {
            Some(Key::Opt(i)) => options::rows().get(*i),
            _ => None,
        }
    }

    /// An answer to the question shown: a card's, Delete all, or the folder offered at the first download.
    pub(super) fn confirm(&mut self, yes: bool, facts: &Facts<'_>) -> Vec<Do> {
        if self.page == Some(Page::Card) {
            return self.card_confirm(yes, facts);
        }
        if let Some(asked) = self.asked.take() {
            return if yes {
                vec![Do::DeleteAll(asked)]
            } else {
                Vec::new()
            };
        }
        if self.offer.is_none() || !yes {
            self.offer = None;
            return Vec::new();
        }
        if let Some((dir, _)) = offer(facts.drives) {
            self.choose(dir)
        } else {
            self.note = Some(BarHint::Folder);
            Vec::new()
        }
    }
}
