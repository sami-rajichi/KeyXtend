//! What a question offers in place of Yes: its asker's list for the source the question names, as the
//! owner offers it through the desk, a language list in the user's order, cut to the theme's `[notice] picks`. Only a
//! waiting question's own list is read, and a pick answers Yes with a value the question showed, any other closing
//! nothing; logs never name a value.

use super::NoticePick;
use crate::hub::Hub;
use crate::hub::sel::ordered;
use kx_module_api::page::ChoiceSource;
use kx_module_api::ports::OwnerSection;
use kx_module_api::{ModuleId, Notice, Offer};

/// The lists read for the waiting questions, by asker and source.
#[derive(Debug, Default)]
pub(in crate::hub) struct Picks(Vec<(ModuleId, ChoiceSource, Vec<NoticePick>)>);

impl Picks {
    /// The lists `lists`, by asker and source.
    pub fn new(lists: Vec<(ModuleId, ChoiceSource, Vec<NoticePick>)>) -> Self {
        Self(lists)
    }

    /// What `notice` offers in place of Yes: nothing for a plain question; `None` while its asker's list is unread.
    pub fn of(&self, notice: &Notice) -> Option<Vec<NoticePick>> {
        let Some(want) = wants(notice) else {
            return Some(Vec::new());
        };
        let found = self.0.iter().find(|(m, s, _)| (*m, *s) == want);
        found.map(|(_, _, list)| list.clone())
    }
}

/// The asker and source of the list `notice` asks with; none for a plain question.
pub(super) fn wants(notice: &Notice) -> Option<(ModuleId, ChoiceSource)> {
    Some((notice.module?, notice.ask?.picks?))
}

/// `owner`'s list for `source`, a language list in the user's order with `layouts` the keyboard's, its first `room`.
fn listed(
    owner: &OwnerSection,
    source: ChoiceSource,
    layouts: &[String],
    room: usize,
) -> Vec<NoticePick> {
    let offers = owner.offers.get(source);
    let pick = |o: &Offer| NoticePick {
        value: o.value.clone(),
        name: o.name.clone(),
    };
    match source {
        ChoiceSource::Langs => ordered(offers, layouts)
            .iter()
            .take(room)
            .map(|o| pick(o.offer))
            .collect(),
        _ => offers.iter().take(room).map(pick).collect(),
    }
}

impl Hub {
    /// The lists `wanted` names, by asker and source, read outside the hub's lock; nothing is read for none.
    pub(in crate::hub) fn picks(&self, wanted: &[(ModuleId, ChoiceSource)]) -> Picks {
        if wanted.is_empty() {
            return Picks::default();
        }
        let room = usize::from(self.themes.shape.notice.picks);
        let langs = wanted.iter().any(|(_, s)| *s == ChoiceSource::Langs);
        let layouts = (langs.then(|| self.face().map(|f| f.langs())))
            .flatten()
            .unwrap_or_default();
        let owners = self.settings_owners();
        let list = |&(module, source): &(ModuleId, ChoiceSource)| {
            let owner = owners.iter().find(|o| o.owner == module);
            let list = owner.map(|o| listed(o, source, &layouts, room));
            (module, source, list.unwrap_or_default())
        };
        Picks::new(wanted.iter().map(list).collect())
    }

    /// Value `value` on shown question `id`: it closes and answers Yes with that value; false when the question did
    /// not show it, as a plain one, an unknown id or a value not offered.
    pub fn pick(&self, id: u64, value: &str) -> bool {
        let mut live = self.lock();
        if !live.notices.offers(id, value) {
            return false;
        }
        let Some(notice) = live.notices.close(id) else {
            return false;
        };
        self.answered(live, notice, true, Some(value));
        true
    }
}
