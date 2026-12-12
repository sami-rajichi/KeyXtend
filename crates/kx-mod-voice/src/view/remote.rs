//! Cloud models as the Models page and Compare list them (design "Choosing"): each switched-on service's
//! models that know the list's language, and its pick waiting for a service Off, with the service, its mark and why
//! one cannot be used now. The pick in use or waiting, and its row's key, are read here too.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    CloudBand, CloudRow, ComparePick, ModelRow, ModelState, PanelButton, ServiceMark, ServiceName,
};

use super::Facts;
use crate::VoiceSettings;
use crate::cloud::{Cloud, Offered};
use crate::panel::{Key, Panel};

impl Panel {
    /// The cloud rows for the list's language, as All and each service's chip list them, each keyed by its service
    /// and pick id, unticked.
    pub(crate) fn cloud_list(facts: &Facts<'_>) -> Vec<(Key, ModelRow)> {
        let Some(cloud) = facts.cloud else {
            return Vec::new();
        };
        let s = facts.settings;
        let used = cloud
            .choice(s, facts.iso())
            .map(|c| key_of(Offered::from(&c)));
        let row = |o: Offered<'_>| {
            let cloud = CloudRow {
                service: o.service.shown(),
                mark: cloud.mark(s, o.service, facts.keyed.contains(&o.service.id)),
                unavailable: cloud.unavailable(s, o.service, o.model),
            };
            let key = key_of(o);
            let model = ModelRow {
                name: Redacted::new(o.name().to_owned()),
                bytes: 0,
                default: false,
                state: ModelState::Ready,
                used: used.as_ref() == Some(&key),
                tick: false,
                fetch: None,
                cloud: Some(cloud),
            };
            (key, model)
        };
        listed(cloud, s, facts.iso()).into_iter().map(row).collect()
    }

    /// The cloud band: cloud off or no service switched on yet; `None` while a service is on.
    pub(crate) fn cloud_band(facts: &Facts<'_>) -> Option<CloudBand> {
        let on = |mark: &ServiceMark| *mark != ServiceMark::Off;
        match facts.cloud.filter(|c| c.on(facts.settings)) {
            None => Some(CloudBand::Off),
            Some(_) if !Self::services(facts).iter().any(|(_, m)| on(m)) => Some(CloudBand::NoneOn),
            Some(_) => None,
        }
    }

    /// A ticked cloud model's buttons: Use while its service is ready, it can be used and it is not in use.
    pub(crate) fn cloud_row_acts(&self, facts: &Facts<'_>) -> Vec<PanelButton> {
        let ticked = self.ticked();
        let list = Self::cloud_list(facts);
        let row = list.iter().find(|(k, _)| Some(k) == ticked).map(|(_, r)| r);
        let usable = row.is_some_and(|r| !r.used && ready(r));
        usable.then_some(PanelButton::Use).into_iter().collect()
    }

    /// Compare's cloud models: the usable ready ones, ticked or not.
    pub(crate) fn compare_clouds(&self, facts: &Facts<'_>) -> Vec<(Key, ComparePick)> {
        let mut list = Vec::new();
        for (key, row) in Self::cloud_list(facts) {
            let Some(cloud) = row.cloud.clone().filter(|_| ready(&row)) else {
                continue;
            };
            let shown = ComparePick {
                name: row.name,
                service: Some(cloud.service),
                tick: self.ticks.contains(&key),
            };
            list.push((key, shown));
        }
        list
    }
}

impl<'a> Facts<'a> {
    /// The language in front's cloud pick, in use or waiting for its service Off (owner, 2026-11-21).
    #[must_use]
    pub fn cloud_pick(&self) -> Option<Offered<'a>> {
        let held = self.cloud_choice().map(|c| Offered::from(&c));
        held.or_else(|| self.waiting())
    }

    /// The key of that pick's row on the Models page.
    pub(crate) fn pick_key(&self) -> Option<Key> {
        self.cloud_pick().map(key_of)
    }
}

/// The ticked cloud models' services among Compare's picks, once each, in the list's order.
pub(super) fn sent_to(list: &[(Key, ComparePick)]) -> Vec<ServiceName> {
    let mut send: Vec<ServiceName> = Vec::new();
    let ticked = list.iter().filter(|(_, c)| c.tick);
    for service in ticked.filter_map(|(_, c)| c.service.as_ref()) {
        if !send.contains(service) {
            send.push(service.clone());
        }
    }
    send
}

/// The models `lang` may pick, with its pick waiting for a service Off among them in the services' order, so the
/// Models page's All shows it with that Off mark (owner, 2026-11-21).
fn listed<'s>(cloud: Cloud<'s>, s: &'s VoiceSettings, lang: &str) -> Vec<Offered<'s>> {
    let mut list = cloud.models(s, lang);
    if let Some(waits) = cloud.waits(s, lang) {
        let rows = cloud.offered(s);
        let order = |o: &Offered<'_>| rows.iter().position(|r| r.id == o.service.id);
        let at = list.iter().position(|o| order(o) > order(&waits));
        list.insert(at.unwrap_or(list.len()), waits);
    }
    list
}

/// True for a cloud model whose service is ready and which can be used now.
fn ready(row: &ModelRow) -> bool {
    row.cloud
        .as_ref()
        .is_some_and(|c| c.mark == ServiceMark::Ready && c.unavailable.is_none())
}

/// The key a cloud model's row is ticked by.
fn key_of(o: Offered<'_>) -> Key {
    Key::Cloud {
        service: o.service.id.clone(),
        model: Redacted::new(o.id().to_owned()),
    }
}
