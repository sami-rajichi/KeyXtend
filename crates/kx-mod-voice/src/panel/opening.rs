//! The chip the Models page opens on, and Use on a cloud model, the one act that moves a language to a service.

use kx_module_api::Redacted;
use kx_module_api::ports::{ModelChip, VoiceTab};

use super::cloud::edit;
use super::{Do, Key, Page, Panel};
use crate::view::Facts;

impl Panel {
    /// Opens `tab` from Home; Models' first opening since the panel opened is on the chip of the language in front's
    /// choice, at the page holding it, and a later one keeps the chip and the search.
    pub(super) fn open_tab(&mut self, tab: VoiceTab, facts: &Facts<'_>) -> Vec<Do> {
        let out = self.go(Page::Tab(tab));
        if tab == VoiceTab::Models && !self.find.chosen() {
            self.opening(facts);
        }
        out
    }

    /// The chip Models first opens on: a cloud choice's service, All while the pick waits for its service Off, else
    /// This PC; the choice's row is held until a page turns.
    fn opening(&mut self, facts: &Facts<'_>) {
        let chip = match (facts.cloud_choice(), facts.waiting()) {
            (Some(choice), _) => ModelChip::Service(choice.service.shown()),
            (None, Some(_)) => ModelChip::All,
            (None, None) => ModelChip::Local,
        };
        self.find.open_on(chip);
        let local = || self.used_choice(facts).map(Key::Model);
        self.hold = facts.pick_key().or_else(local);
    }

    /// The ticked cloud model's service and pick id, on a page that ticks one.
    pub(crate) fn cloud_ticked(&self) -> Option<(String, Redacted<String>)> {
        match self.ticked() {
            Some(Key::Cloud { service, model }) => Some((service.clone(), model.clone())),
            _ => None,
        }
    }

    /// Use on service `service`'s `model` for the list's language, while the rules take it.
    pub(super) fn cloud_pick(&mut self, service: &str, model: &str, facts: &Facts<'_>) -> Vec<Do> {
        self.ticks.clear();
        let iso = facts.iso().to_owned();
        edit(facts, |c, s| c.pick(s, &iso, service, model))
    }
}
