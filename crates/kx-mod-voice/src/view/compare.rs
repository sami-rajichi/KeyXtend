//! The Compare page: the picked set text with every model it may run, local then cloud, one ticking list under its
//! find row (P13.5 design §5), each ticked model's turn while they run, and the results with their day and device; the
//! Summary is `summary`'s. A text shows only for a language with no set text.

use kx_module_api::ports::{
    CompareMic, CompareRow, CompareRun, CompareSheet, Pages, PanelButton, VoiceSheet,
};

use super::find::found;
use super::remote::sent_to;
use super::{Facts, device, short};
use crate::compare::Line;
use crate::flow::{Lend, net_why};
use crate::panel::{Key, Panel};

impl Panel {
    /// The Compare page as it stands: the set text, each model's turn while they run, the results, or the Summary while
    /// the list's language has set texts.
    pub(super) fn compare_sheet(&mut self, facts: &Facts<'_>) -> (VoiceSheet, Pages) {
        if self.summary.is_some() && self.text_count(facts) == 0 {
            self.summarise(false);
        }
        if self.summary.is_some() {
            return self.summary_sheet(facts);
        }
        if let Some((at, models)) = self.compare.running() {
            let name = models
                .get(at.unwrap_or(0))
                .map(|(name, _)| (*name).clone())
                .unwrap_or_default();
            let lang = facts.lang();
            let runs = models.iter().enumerate().map(|(i, (name, step))| {
                let run = CompareRun {
                    name: (*name).clone(),
                    step: *step,
                    why: self
                        .compare
                        .why(i)
                        .map(|(f, renews)| net_why(f, &lang, renews)),
                };
                (Key::Plain, run)
            });
            let (at, of) = (short(at.unwrap_or(0) + 1), short(models.len()));
            let (rows, pages) = self.paged(runs.collect());
            let sheet = CompareSheet::Running { at, of, name, rows };
            return (VoiceSheet::Compare(sheet), pages);
        }
        if !self.compare.results().is_empty() {
            return self.results_sheet(facts);
        }
        self.ready_sheet(facts)
    }

    /// The picked set text with every pick counted, the shown page of them as the find row narrows them, the services a
    /// ticked one sends to, and whether a model is still to download; while it records, every one its plan runs, with
    /// no find row or note, as a run draws none.
    fn ready_sheet(&mut self, facts: &Facts<'_>) -> (VoiceSheet, Pages) {
        let entrants = self.entrants(facts);
        let recording = self.compare.recording();
        let all = if recording {
            self.planned_picks()
        } else {
            self.compare_picks(&entrants, facts)
        };
        let (models, send) = (short(all.len()), sent_to(&all));
        let (list, find) = if recording {
            (all, None)
        } else {
            let found = found(&self.picks.find, all, facts);
            (found.list, Some(found.row))
        };
        self.picks
            .find
            .drew(find.as_ref().map_or(&[], |f| &f.chips));
        let (picks, pages) = self.paged(list);
        let first = entrants.iter().find(|(key, _)| self.ticks.contains(key));
        let sheet = CompareSheet::Ready {
            models,
            device: device::label(facts, first.map(|(_, e)| &e.ready)),
            mic: mic(self.compare.lend()),
            picks,
            find,
            send,
            text: self.text_pick(facts),
            missing: !recording && self.missing(facts),
        };
        (VoiceSheet::Compare(sheet), pages)
    }

    /// The results, ticked to use one for the language.
    fn results_sheet(&mut self, facts: &Facts<'_>) -> (VoiceSheet, Pages) {
        let ticks = self.ticks.clone();
        let list: Vec<(Key, CompareRow)> = (self.compare.results().iter())
            .map(|line| {
                let key = result_key(line);
                let row = compare_row(line, ticks.contains(&key));
                (key, row)
            })
            .collect();
        let (day, auto) =
            (self.compare.plan()).map_or((facts.now.date, false), |p| (p.day, p.auto));
        let device = device::ran_on(facts, auto, self.compare.served());
        let (rows, pages) = self.paged(list);
        let sheet = CompareSheet::Results { day, device, rows };
        (VoiceSheet::Compare(sheet), pages)
    }

    /// The Compare page's buttons that act now: the Summary on its set text and beside Compare again on its results,
    /// while the list's language has set texts.
    pub(crate) fn compare_acts(&self, facts: &Facts<'_>) -> Vec<PanelButton> {
        if self.compare.busy() {
            return vec![PanelButton::Cancel];
        }
        if self.summary.is_some() {
            return Vec::new();
        }
        let summary = (self.text_count(facts) > 0).then_some(PanelButton::Summary);
        if self.compare.results().is_empty() {
            return summary.into_iter().collect();
        }
        let ticked = matches!(self.ticked(), Some(Key::Score(_) | Key::Cloud { .. }));
        let mut acts = vec![PanelButton::Rerun];
        acts.extend(summary);
        acts.extend(ticked.then_some(PanelButton::Use));
        acts
    }
}

/// A result's row; its text, in a copy wiped on drop, only with no set text.
fn compare_row(line: &Line, tick: bool) -> CompareRow {
    CompareRow {
        name: line.name.clone(),
        wrong: line.wrong,
        words: line.words,
        wait_ms: line.wait_ms,
        mb: line.mb,
        text: line.text.clone(),
        cloud: line.cloud.as_ref().map(|r| r.shown.clone()),
        tick,
    }
}

/// What a result's row is ticked by: its file's fingerprint, or its cloud model, which Use then picks.
fn result_key(line: &Line) -> Key {
    match (&line.cloud, line.print) {
        (Some(r), _) => Key::Cloud {
            service: r.service.clone(),
            model: r.model.clone(),
        },
        (None, Some(print)) => Key::Score(print),
        (None, None) => Key::Plain,
    }
}

/// Where Compare's microphone stands while its run holds it as `lend`; closed once its models write.
fn mic(lend: Lend) -> CompareMic {
    match lend {
        Lend::Prep => CompareMic::Opening,
        Lend::Listen => CompareMic::Reading,
        Lend::Off | Lend::Write => CompareMic::Closed,
    }
}
