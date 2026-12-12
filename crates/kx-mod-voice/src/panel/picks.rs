//! Compare's picks (P13.5 design §5, ADR-0072): this PC's ready models in the language's order, then the cloud models
//! ready to send to, one ticking list under its own find row. Its local picks tick, and its set text is picked again,
//! each time Compare opens from outside its steps and when the list's language changes; a run's ticks wait while its
//! results tick one.

use std::mem;

use kx_module_api::ports::{ComparePick, LayoutChanged};

use super::{Do, Find, Key, Panel, wrap};
use crate::compare::{Act, Entrant};
use crate::view::Facts;

/// Compare's find row, what its ticks are for, and the layout its run was planned in.
#[derive(Clone, Debug, Default)]
pub(crate) struct Picks {
    /// Its find row, which lasts while the panel is open.
    pub(crate) find: Find,
    /// The list's language the ticks are for; `None` once Compare opens from outside its steps, so its locals tick.
    lang: Option<String>,
    /// A run's ticks, kept while its results tick one, for Compare again.
    kept: Option<Vec<Key>>,
    /// The layout the last run was planned in, which the list keeps until Compare is left or its line aimed.
    run: Option<LayoutChanged>,
    /// The picked set text's place; `None` until Compare draws it in the list's language, which picks the first unread.
    pub(crate) text: Option<u8>,
}

impl Picks {
    /// Compare is left: its line lets go, and its next opening ticks the locals and picks its set text again; the find
    /// row's chip and search stay.
    pub(super) fn leave(&mut self) {
        self.find.release();
        (self.lang, self.kept, self.run, self.text) = (None, None, None, None);
    }

    /// A run started for `front`'s language: the line lets go, and the run keeps that language.
    pub(super) fn started(&mut self, front: &LayoutChanged) {
        self.find.release();
        self.run = Some(front.clone());
    }

    /// The layout Compare's line holds once aimed: the list's as it stands, so a run's, which the list then lets go,
    /// else `front`.
    pub(super) fn aiming(&mut self, front: &LayoutChanged) -> LayoutChanged {
        self.run.take().unwrap_or_else(|| front.clone())
    }
}

impl Panel {
    /// The layout whose language the shown list is in when it is not the one in front: a Compare run's, from Start
    /// until Compare is left or its line aimed, else a find line's held one.
    pub(crate) fn list_front(&self) -> Option<LayoutChanged> {
        self.picks.run.clone().or_else(|| self.held_front())
    }

    /// Whether a Compare run is open: running, or its results shown.
    pub(crate) fn run_open(&self) -> bool {
        self.compare.busy() || !self.compare.results().is_empty()
    }

    /// Compare's picks: the local `entrants` in their order, then the cloud models ready to send to, each with its tick
    /// once the ticks follow the list.
    pub(crate) fn compare_picks(
        &mut self,
        entrants: &[(Key, Entrant)],
        facts: &Facts<'_>,
    ) -> Vec<(Key, ComparePick)> {
        let local = entrants.iter().map(|(key, e)| {
            let pick = ComparePick {
                name: e.name.clone(),
                service: None,
                tick: false,
            };
            (key.clone(), pick)
        });
        let mut picks: Vec<_> = local.chain(self.compare_clouds(facts)).collect();
        self.follow_picks(&picks, facts.iso());
        for (key, pick) in &mut picks {
            pick.tick = self.ticks.contains(key);
        }
        picks
    }

    /// The ticks follow `picks` in language `iso`: every local one ticks when Compare opened or the language changed,
    /// when its set text is picked again, and a tick the list no longer holds goes.
    fn follow_picks(&mut self, picks: &[(Key, ComparePick)], iso: &str) {
        if self.picks.lang.as_deref() != Some(iso) {
            (self.picks.lang, self.picks.text) = (Some(iso.to_owned()), None);
            let local = picks.iter().filter(|(_, p)| p.service.is_none());
            self.ticks = local.map(|(key, _)| key.clone()).collect();
        }
        self.ticks.retain(|t| picks.iter().any(|(key, _)| key == t));
    }

    /// Compare's picks while it records: the ones its plan runs, local then cloud, ticked.
    pub(crate) fn planned_picks(&self) -> Vec<(Key, ComparePick)> {
        let Some(plan) = self.compare.plan() else {
            return Vec::new();
        };
        let local = plan.entrants.iter().map(|e| {
            let key = self
                .choice_of(&e.ready.print)
                .map_or(Key::Plain, Key::Model);
            let pick = ComparePick {
                name: e.name.clone(),
                service: None,
                tick: true,
            };
            (key, pick)
        });
        let cloud = plan.clouds.iter().map(|r| {
            let key = Key::Cloud {
                service: r.service.clone(),
                model: r.model.clone(),
            };
            let pick = ComparePick {
                name: r.name.clone(),
                service: Some(r.shown.clone()),
                tick: true,
            };
            (key, pick)
        });
        local.chain(cloud).collect()
    }

    /// Compare's `acts` as the actor's; once its results show, the run's ticks are kept for Compare again, so no
    /// result starts ticked.
    pub(super) fn ran(&mut self, acts: Vec<Act>) -> Vec<Do> {
        if !self.compare.results().is_empty() && self.picks.kept.is_none() {
            self.picks.kept = Some(mem::take(&mut self.ticks));
        }
        wrap(acts)
    }

    /// Compare again: back to the set text with the last run's ticks.
    pub(super) fn again(&mut self) {
        self.compare.reset();
        self.ticks = self.picks.kept.take().unwrap_or_default();
    }
}
