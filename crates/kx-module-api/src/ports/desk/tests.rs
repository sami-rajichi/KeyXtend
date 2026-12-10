//! The desk port: its key and gate, a fake that answers as the file would, and a `Debug` that hides values.

use super::*;
use crate::page::Page;
use crate::{Settings, validate_as};
use serde::{Deserialize, Serialize};

/// The most `chips` the sample section takes.
const MOST: u32 = 7;
/// The sample owner.
const OWNER: ModuleId = ModuleId::new("predict");
/// The sample owner's defaults.
const DEFAULTS: &str = "chips = 3\ndomains = [\"shipped.example\"]";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    chips: u32,
    domains: Vec<String>,
}

impl Settings for Sample {
    fn check(&self) -> Result<(), SettingsError> {
        crate::within("chips", self.chips, &(1..=MOST))
    }
}

/// One owner with a page, answering as its own check does.
struct Desk {
    values: Table,
}

impl SettingsDesk for Desk {
    fn sections(&self) -> Vec<OwnerSection> {
        let page = Page::parse(
            "[[rows]]\nkey = \"chips\"\nkind = \"number\"\nsection = \"predict\"\norder = 1\nstep = 1\nunit = \"count\"\n",
        );
        vec![OwnerSection {
            owner: OWNER,
            page: page.ok().map(Arc::new),
            values: self.values.clone(),
            defaults: DEFAULTS.parse().unwrap(),
            state: SectionState::Editable,
            offers: Arc::default(),
        }]
    }

    fn try_values(&self, owner: ModuleId, changes: &Table) -> Result<(), SettingsError> {
        if owner != OWNER {
            return Err(SettingsError::Invalid("no such section".into()));
        }
        let mut next = self.values.clone();
        next.extend(changes.clone());
        validate_as::<Sample>(&next)
    }

    fn features(&self) -> Vec<Feature> {
        let feature = |id, state| Feature {
            id: ModuleId::new(id),
            state,
        };
        vec![
            feature("voice", FeatureState::Waits(OWNER)),
            feature("snip", FeatureState::Blocked),
        ]
    }
}

/// The sample desk with `chips = 5` and one private ending.
fn desk() -> Desk {
    let values = "chips = 5\ndomains = [\"private.example\"]"
        .parse()
        .unwrap();
    Desk { values }
}

#[test]
fn the_desk_needs_edit_settings() {
    assert_eq!(SettingsDeskKey::ID.as_str(), "settings-desk");
    assert_eq!(SettingsDeskKey::CAPABILITY, Some(Capability::EditSettings));
}

#[test]
fn a_row_steps_through_the_desks_answer() {
    let desk: Box<dyn SettingsDesk> = Box::new(desk());
    let section = desk.sections().remove(0);
    let page = section.page.unwrap();
    let accept = |v: &toml::Value| {
        let change = Table::from_iter([(page.rows[0].key.clone(), v.clone())]);
        desk.try_values(section.owner, &change).is_ok()
    };
    let at_most: Table = format!("chips = {MOST}").parse().unwrap();
    let mut values = section.values.clone();
    values.extend(at_most);
    assert!(page.rows[0].ends(&values, accept).high);
    assert!(
        desk.try_values(ModuleId::new("other"), &Table::new())
            .is_err()
    );
    let states: Vec<FeatureState> = desk.features().iter().map(|f| f.state).collect();
    assert_eq!(states, [FeatureState::Waits(OWNER), FeatureState::Blocked]);
}

#[test]
fn an_owner_section_carries_its_defaults_for_reset_and_changed() {
    let section = desk().sections().remove(0);
    let key = section.page.as_ref().unwrap().rows[0].key.as_str();
    assert_eq!(section.defaults.get(key), Some(&toml::Value::Integer(3)));
    let changed = section
        .values
        .iter()
        .filter(|(k, v)| section.defaults.get(*k) != Some(*v));
    assert_eq!(
        changed.count(),
        2,
        "chips and domains differ from their defaults"
    );
}

#[test]
fn a_sections_debug_names_its_keys_but_never_a_value() {
    let shown = format!("{:?}", desk().sections());
    assert!(
        shown.contains("chips") && shown.contains("domains"),
        "{shown}"
    );
    for value in ["private.example", "shipped.example", "5", "3"] {
        assert!(!shown.contains(value), "{shown} shows {value}");
    }
}

#[test]
fn a_section_whose_owner_offers_no_list_offers_none_for_any_source() {
    let section = desk().sections().remove(0);
    let sources = crate::page::ChoiceSource::ALL;
    assert!(sources.iter().all(|&s| section.offers.get(s).is_empty()));
}
