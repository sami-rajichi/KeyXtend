//! Compare's acts on the panel: Start with the set text the ui shows and its place, Cancel, Compare again, Use for
//! this language on a ticked result and the Summary; and the notes of Compare's run.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    CloudNote, ComparePick, DevicePick, Fingerprint, PanelButton, Renewal, SpeechNote, VoiceTab,
};

use super::{Choice, Do, Key, Page, Panel, wrap};
use crate::compare::{Entrant, Plan, Remote};
use crate::folder::Print;
use crate::models::table;
use crate::view::Facts;

impl Panel {
    /// Start, on the set text at `at` alone: it is read aloud once, then each ticked cloud model gets it and each
    /// ticked local model writes it, for the list's language, which the run keeps as the line lets go; nothing with no
    /// tick, while a dictation runs or the Summary shows, or for a place the list does not hold with words.
    pub(super) fn start(&mut self, set: &Redacted<String>, at: u8, facts: &Facts<'_>) -> Vec<Do> {
        let shown = self.page == Some(Page::Tab(VoiceTab::Compare));
        if !shown || self.summary.is_some() || self.run_open() || facts.dictating {
            return Vec::new();
        }
        let held = self.list_front();
        let facts = &facts.holding(held.as_ref());
        let Some(text) = self.text_start(set.expose(), at, facts) else {
            return Vec::new();
        };
        let entrants = self.entrants(facts);
        let picks = self.compare_picks(&entrants, facts);
        let ticked = |(key, e): (Key, Entrant)| self.ticks.contains(&key).then_some(e);
        let plan = Plan {
            lang: facts.iso().to_owned(),
            set: set.clone(),
            text,
            entrants: entrants.into_iter().filter_map(ticked).collect(),
            clouds: remotes(picks),
            day: facts.now.date,
            auto: facts.settings.device() == DevicePick::Auto,
        };
        let acts = self.compare.start(plan, facts.settings);
        if !acts.is_empty() {
            self.picks.started(facts.front);
            self.picks.text = Some(text);
        }
        wrap(acts)
    }

    /// The ready models that know the language in front, in its order, then the other files that do, each as the
    /// language would get it, keyed as the Models page keys it.
    pub(crate) fn entrants(&self, facts: &Facts<'_>) -> Vec<(Key, Entrant)> {
        let (Ok(table), iso) = (table(), facts.iso()) else {
            return Vec::new();
        };
        let stock = self.stock(facts);
        let rows = (table.order(iso).rows.into_iter()).filter_map(|r| {
            let entrant = Entrant {
                name: Redacted::new(r.name.clone()),
                ready: stock.row(r, iso).ok()?,
            };
            Some((Key::Model(Choice::Row(r.id.clone())), entrant))
        });
        let others = (self.folder.others()).filter_map(|f| {
            let entrant = Entrant {
                name: Redacted::new(f.name.clone()),
                ready: stock.file(f, iso).ok()?,
            };
            Some((Key::Model(Choice::File(f.name.clone())), entrant))
        });
        rows.chain(others).collect()
    }

    /// A Compare button.
    pub(super) fn compare_button(&mut self, button: PanelButton, facts: &Facts<'_>) -> Vec<Do> {
        match button {
            PanelButton::Cancel => wrap(self.compare.cancel()),
            PanelButton::Rerun => {
                self.again();
                Vec::new()
            }
            PanelButton::Summary => {
                self.summarise(true);
                Vec::new()
            }
            PanelButton::Use => {
                let choice = match self.ticked() {
                    Some(Key::Score(print)) => self.choice_of(print),
                    _ => None,
                };
                choice.map_or_else(Vec::new, |c| self.pick(&c, facts))
            }
            _ => Vec::new(),
        }
    }

    /// A note from cloud model `at` of Compare's run `take`, `wait_ms` after the send, a used allowance with `renews`.
    pub fn compare_net(
        &mut self,
        take: u32,
        at: usize,
        note: CloudNote,
        wait_ms: u32,
        renews: Option<Renewal>,
    ) -> Vec<Do> {
        let acts = self.compare.net(take, at, note, wait_ms, renews);
        self.ran(acts)
    }

    /// A note from Compare's run `take`.
    pub fn compare_note(&mut self, take: u32, note: SpeechNote) -> Vec<Do> {
        let acts = self.compare.note(take, note);
        self.ran(acts)
    }

    /// The model a fingerprint names: its row, else the folder's file.
    pub(super) fn choice_of(&self, print: &Fingerprint) -> Option<Choice> {
        if let Some(row) = table().ok().and_then(|t| t.printed(print)) {
            return Some(Choice::Row(row.id.clone()));
        }
        let file = self
            .folder
            .others()
            .find(|f| f.print == Print::Known(*print));
        file.map(|f| Choice::File(f.name.clone()))
    }
}

/// The ticked cloud models among Compare's `picks`, in the list's order, as the run sends to them.
fn remotes(picks: Vec<(Key, ComparePick)>) -> Vec<Remote> {
    let remote = |(key, pick): (Key, ComparePick)| match (key, pick.service) {
        (Key::Cloud { service, model }, Some(shown)) if pick.tick => Some(Remote {
            name: pick.name,
            shown,
            service,
            model,
        }),
        _ => None,
    };
    picks.into_iter().filter_map(remote).collect()
}
