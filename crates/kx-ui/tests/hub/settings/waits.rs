//! The refusals on the Features page: Try again on a waiting feature retries its failed or unlisted
//! provider, one waiting for a provider the user switched off says to switch it on, and a refused click names its
//! reason only where its button shows, until a new click, a taken switch or the window opening again.

use super::en;
use super::features::{modules, open, page, row, states};
use kx_module_api::ports::FeatureState::{Failed, Off, On, Waits};
use kx_ui::settings_acts as acts;
use kx_ui::{FeatureRefused, Request};
use serde_json::Value as Json;

#[test]
fn try_again_on_a_waiting_feature_retries_its_failed_or_unlisted_provider() {
    let [provider, waits, unlisted, waits_unlisted, ..] = modules();
    let rig = page(&[
        (provider, Failed),
        (waits, Waits(provider)),
        (waits_unlisted, Waits(unlisted)),
    ]);
    assert_eq!(row(&rig, waits_unlisted)["retry"], true);
    assert!(rig.act(acts::RETRY, waits.as_str(), "", 0));
    assert!(rig.act(acts::RETRY, waits_unlisted.as_str(), "", 0));
    let want = [Request::Retry(provider), Request::Retry(unlisted)];
    assert_eq!(rig.sent(), want, "never the waiting module itself");
}

#[test]
fn a_feature_waiting_for_a_provider_switched_off_says_to_switch_it_on() {
    let [provider, waits, ..] = modules();
    let rig = page(&[(provider, Off), (waits, Waits(provider))]);
    let waiting = row(&rig, waits);
    let t = en();
    let named = t.set_waits_off(&t.name_of("module", provider.as_str()));
    assert_eq!(waiting["note"], named, "it names the provider to switch on");
    assert_ne!(named, t.set_waits(&t.name_of("module", provider.as_str())));
    assert_eq!(
        (waiting["switch"].clone(), waiting["retry"].clone()),
        (true.into(), false.into())
    );
    assert!(
        !rig.act(acts::RETRY, waits.as_str(), "", 0),
        "nothing to try again"
    );
    assert!(rig.sent().is_empty());
}

#[test]
fn a_refused_click_names_its_reason_where_its_button_shows() {
    let [on, off, _, failed, blocked, _] = modules();
    let rig = page(&states());
    let (t, hub) = (en(), &rig.rig.hub);
    hub.settings_switched(on, Some(FeatureRefused::Retry));
    assert_eq!(
        row(&rig, on)["note"],
        Json::Null,
        "a notice's Try again on a running row"
    );
    hub.settings_switched(on, Some(FeatureRefused::Switch));
    hub.settings_switched(failed, Some(FeatureRefused::Retry));
    hub.settings_switched(off, Some(FeatureRefused::KeptOff));
    hub.settings_switched(blocked, Some(FeatureRefused::Retry));
    let note = |m| row(&rig, m)["note"].clone();
    assert_eq!(
        note(on),
        t.text("set-note.switch-refused"),
        "a switch's own words"
    );
    assert_eq!(note(failed), t.text("set-note.failed"));
    assert_eq!(note(off), t.text("set-note.kept-off"), "KeptOff is named");
    assert_eq!(
        note(blocked),
        t.text("set-note.blocked"),
        "its one fixed reason"
    );
}

#[test]
fn a_refusal_clears_on_a_new_click_a_taken_switch_or_opening_again() {
    let [on, off, ..] = modules();
    let rig = page(&[(on, On), (off, Off)]);
    let hub = &rig.rig.hub;
    hub.settings_switched(on, Some(FeatureRefused::Switch));
    hub.settings_switched(off, Some(FeatureRefused::Switch));
    assert!(rig.act(acts::FEATURE, on.as_str(), "", 0));
    assert_eq!(row(&rig, on)["note"], Json::Null, "a new click");
    hub.settings_switched(off, None);
    assert_eq!(row(&rig, off)["note"], Json::Null, "a switch the app took");
    hub.settings_switched(on, Some(FeatureRefused::Switch));
    hub.settings_close();
    open(&rig);
    assert_eq!(row(&rig, on)["note"], Json::Null, "opening again");
}
