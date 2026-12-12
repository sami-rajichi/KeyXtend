//! The Models page (P13.5 design §5): the language's models in its order, the other files that may know it, then each
//! service's models, narrowed by the find row; under This PC, the best model's note, the slow-PC line, the folder line
//! and the first download's folder question, and under All the cloud band in a row's place while nothing is searched.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    Device, ModelChip, ModelRow, ModelState, ModelsSheet, Pages, PanelButton, VoiceSheet,
};

use super::Facts;
use super::find::found;
use crate::folder::{File, Print, offer};
use crate::models::{Pick, Ranked, Row, code_in, table};
use crate::panel::{Choice, Key, Panel};

impl Panel {
    /// The Models page: the language's whole list narrowed by the find row, with the local lines under This PC and,
    /// under All while nothing is searched, the cloud band in the last row's place.
    pub(super) fn models_sheet(&mut self, facts: &Facts<'_>) -> (VoiceSheet, Pages) {
        let found = found(&self.find, self.models_all(facts), facts);
        self.find.drew(&found.row.chips);
        let all = found.row.chips.get(usize::from(found.row.chip)) == Some(&ModelChip::All);
        let band = Self::cloud_band(facts).filter(|_| all && !found.searched);
        let rows = found.list.into_iter().map(|(key, row)| (key, Some(row)));
        // The band takes a row's place after the list, so the paging counts it; a click there does nothing.
        let (shown, pages) = self.paged(rows.chain(band.map(|_| (Key::Plain, None))).collect());
        let band = band.filter(|_| shown.iter().any(Option::is_none));
        let local = self.find.local();
        let order = table().ok().map(|t| t.order(facts.iso()));
        let best = order.as_ref().and_then(Ranked::first).filter(|_| local);
        let job_mb = facts.settings.job_mb;
        let slow = (best.zip(facts.cpu()))
            .is_some_and(|(r, cpu)| r.not_here(&cpu.memory, job_mb).is_some());
        let asked = self.offer.as_ref().and_then(|_| offer(facts.drives));
        let sheet = ModelsSheet {
            rows: shown.into_iter().flatten().collect(),
            best: best.map(|r| r.name.clone()),
            untested: local && order.is_some_and(|o| o.untested),
            slow,
            folder: self.folder.line(facts.drives).filter(|_| local),
            offer: asked.map(|(_, line)| line).filter(|_| local),
            band,
            find: found.row,
        };
        (VoiceSheet::Models(sheet), pages)
    }

    /// The language's whole list with its ticks: the local rows in its order and the other files, then each service's
    /// models in the Cloud page's order.
    fn models_all(&self, facts: &Facts<'_>) -> Vec<(Key, ModelRow)> {
        let local = self.model_list(facts).into_iter();
        let local = local.map(|(choice, row)| (Key::Model(choice), row));
        let mut list: Vec<_> = local.chain(Self::cloud_list(facts)).collect();
        for (key, row) in &mut list {
            row.tick = self.ticks.contains(key);
        }
        list
    }

    /// The Models page's buttons that act now: the folder's under This PC, then the ticked row's, by its kind.
    pub(crate) fn models_acts(&self, facts: &Facts<'_>) -> Vec<PanelButton> {
        let mut acts = Vec::new();
        if self.find.local() {
            acts.push(PanelButton::Change);
            acts.extend(self.folder.dir().map(|_| PanelButton::Open));
        }
        match self.ticked() {
            Some(Key::Model(choice)) => acts.extend(self.local_acts(choice, facts)),
            Some(Key::Cloud { .. }) => acts.extend(self.cloud_row_acts(facts)),
            _ => {}
        }
        acts
    }

    /// The ticked local model `choice`'s buttons: Use, Download or Delete file, as its file stands.
    fn local_acts(&self, choice: &Choice, facts: &Facts<'_>) -> Vec<PanelButton> {
        let mut acts = Vec::new();
        let state = self.state_of(choice, facts);
        let fetching = matches!(choice, Choice::Row(id) if self.fetches.state(id).is_some());
        let used = self.used_choice(facts).as_ref() == Some(choice);
        let usable = state == Some(ModelState::Ready) || self.other_knows(choice, facts);
        let waits = self.fetches.busy() || self.folder.reading() || self.offer.is_some();
        let taken = self.taken(choice).is_some();
        // The model in use keeps its file, as in the mock-up; a file in the way of its name can still go.
        let own = matches!(state, Some(ModelState::Ready | ModelState::Other)) && !used;
        let missing = state == Some(ModelState::Missing) && !taken;
        acts.extend((usable && !used).then_some(PanelButton::Use));
        acts.extend((missing && !waits).then_some(PanelButton::Download));
        acts.extend(((taken || own) && !fetching).then_some(PanelButton::Delete));
        acts
    }

    /// Every model row for the language in front, in order, unticked.
    pub(crate) fn model_list(&self, facts: &Facts<'_>) -> Vec<(Choice, ModelRow)> {
        let Ok(table) = table() else {
            return Vec::new();
        };
        let order = table.order(facts.iso());
        let used = self.used_choice(facts);
        let default = order.first().map(|r| r.id.as_str());
        let row = |r: &Row| {
            let choice = Choice::Row(r.id.clone());
            let model = ModelRow {
                name: Redacted::new(r.name.clone()),
                bytes: r.bytes,
                default: default == Some(r.id.as_str()),
                state: self.state_of(&choice, facts).unwrap_or(ModelState::Missing),
                used: used.as_ref() == Some(&choice),
                tick: false,
                fetch: self.fetches.state(&r.id),
                cloud: None,
            };
            (choice, model)
        };
        let mut list: Vec<(Choice, ModelRow)> = order.rows.iter().map(|r| row(r)).collect();
        let others = self.folder.others().filter(|f| self.may_know(f, facts));
        list.extend(others.map(|f| other_row(f, used.as_ref())));
        list
    }

    /// Where `choice`'s file stands; `None` for an other file no longer there.
    pub(crate) fn state_of(&self, choice: &Choice, facts: &Facts<'_>) -> Option<ModelState> {
        let row = match choice {
            Choice::Row(id) => table().ok()?.get(id)?,
            Choice::File(name) => return self.folder.file(name).map(|_| ModelState::Other),
        };
        let not_here = |d: &Device| row.not_here(&d.memory, facts.settings.job_mb);
        if let Some(not_here) = facts.cpu().and_then(not_here) {
            return Some(not_here);
        }
        Some(
            self.folder
                .of(row)
                .map_or(ModelState::Missing, |_| ModelState::Ready),
        )
    }

    /// The local model used for the language in front, as the flow's `Supply` finds it; none while a cloud pick holds
    /// or waits for its service Off.
    pub(crate) fn used_choice(&self, facts: &Facts<'_>) -> Option<Choice> {
        if facts.cloud_pick().is_some() {
            return None;
        }
        let table = table().ok()?;
        let default = || {
            table
                .default_for(facts.iso())
                .map(|r| Choice::Row(r.id.clone()))
        };
        match table.used(facts.iso(), &facts.settings.picks)? {
            Pick::Row(row) => Some(Choice::Row(row.id.clone())),
            Pick::File(name) => match self.folder.file(name).map(|f| f.print) {
                Some(Print::Known(p)) => match table.printed(&p) {
                    Some(row) => Some(Choice::Row(row.id.clone())),
                    None => Some(Choice::File(name.to_owned())),
                },
                Some(_) => Some(Choice::File(name.to_owned())),
                None => default(),
            },
        }
    }

    /// True for an other file whose facts name the language in front, so Use may pick it.
    fn other_knows(&self, choice: &Choice, facts: &Facts<'_>) -> bool {
        let Choice::File(name) = choice else {
            return false;
        };
        let print = self.folder.file(name).map(|f| f.print);
        let facts_of = |p| self.folder.facts(&p);
        let known = match print {
            Some(Print::Known(p)) => facts_of(p),
            _ => None,
        };
        known.is_some_and(|f| code_in(f, facts.iso()).is_some())
    }

    /// True for an other file whose facts are unread or name the language in front.
    fn may_know(&self, file: &File, facts: &Facts<'_>) -> bool {
        let Print::Known(print) = file.print else {
            return false;
        };
        let wanted = self.folder.wants_facts(&print);
        let named = self
            .folder
            .facts(&print)
            .is_some_and(|f| code_in(f, facts.iso()).is_some());
        wanted || named
    }
}

/// An other file's row: Other file, not checked.
fn other_row(file: &File, used: Option<&Choice>) -> (Choice, ModelRow) {
    let choice = Choice::File(file.name.clone());
    let model = ModelRow {
        name: Redacted::new(file.name.clone()),
        bytes: file.bytes,
        default: false,
        state: ModelState::Other,
        used: used == Some(&choice),
        tick: false,
        fetch: None,
        cloud: None,
    };
    (choice, model)
}
