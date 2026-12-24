//! The new-version look's grants (ADR-0111): its feature is a default and the build ships it, it holds `Network` and
//! `OpenLink` alone, it alone asks for the look, and it asks for no other service of the network.

use super::{asking, defaults, features, holders, reached};
use crate::rig::Rig;
use kx_module_api::ports::{CalendarKey, News, NewsKey, WebLinkKey};
use kx_module_api::{Capability, ModuleId, ServiceKey};
use kx_platform_fake::FakeNews;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The news module's feature.
const NEWS_FEATURE: &str = "mod-news";

/// The modules whose jobs reach the network: voice typing's and the new-version look's, written once for every test.
pub(super) fn online() -> BTreeSet<ModuleId> {
    BTreeSet::from([kx_mod_voice::ID, kx_mod_news::ID])
}

#[test]
fn mod_news_is_a_default_feature_and_a_released_build_ships_it() {
    assert!(defaults(&features()).contains(&NEWS_FEATURE));
    let shipped = Rig::shipped();
    assert!(shipped.iter().any(|m| m.manifest().id == kx_mod_news::ID));
}

#[test]
fn only_the_voice_and_news_modules_hold_the_network() {
    assert_eq!(holders(Capability::Network), online(), "ADR-0047, ADR-0111");
}

#[test]
fn the_news_module_holds_the_network_and_the_link_and_asks_for_one_look() {
    let manifest = &kx_mod_news::MANIFEST;
    let gates = [Capability::Network, Capability::OpenLink];
    assert_eq!(manifest.capabilities, gates);
    let asks = [NewsKey::ID, WebLinkKey::ID, CalendarKey::ID];
    assert_eq!(manifest.requires, asks, "no cloud speech, no model files");
    assert_eq!(asking(&[NewsKey::ID]), BTreeSet::from([kx_mod_news::ID]));
}

#[test]
fn the_look_reaches_only_the_networks_holders() {
    let news: Arc<dyn News> = Arc::new(FakeNews::new());
    assert_eq!(reached::<NewsKey>(&Rig::new(), &news), online(), "its gate");
}
