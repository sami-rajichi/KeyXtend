//! Edge 16: the Features page lists every feature the desk posts, each with its switch, its reason and Try again as its
//! state allows; the list is read again when the window opens and after each drained request. Ids come from the real
//! owners, so no module id is typed in.

use super::{SetRig, en, real};
use kx_module_api::page::{Control, SubPage};
use kx_module_api::ports::{Feature, FeatureState};
use kx_module_api::{ModuleId, Notice, keys};
use kx_ui::Request;
use kx_ui::i18n::spelled;
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;
use std::sync::Arc;

/// The owner and key of the row that opens the Features page, and its section's name.
fn features_row() -> (ModuleId, String, String) {
    let opens = |o: &kx_module_api::ports::OwnerSection| {
        let page = o.page.as_ref()?;
        let row = page
            .rows
            .iter()
            .find(|r| r.control == Control::Opens(SubPage::Features))?;
        Some((o.owner, row.key.clone(), spelled(row.section)))
    };
    real().iter().find_map(opens).unwrap()
}

/// Six module ids from the real owners, none the ui's or the Features row's owner.
pub(super) fn modules() -> [ModuleId; 6] {
    let (holder, ..) = features_row();
    let ids: Vec<ModuleId> = real().into_iter().map(|o| o.owner).collect();
    let others = ids.into_iter().filter(|o| *o != kx_ui::ID && *o != holder);
    others.take(6).collect::<Vec<_>>().try_into().unwrap()
}

/// The features' rows on the page shown.
fn rows(rig: &SetRig) -> Vec<Json> {
    rig.view()["features"].as_array().unwrap().clone()
}

/// The row of feature `module`.
pub(super) fn row(rig: &SetRig, module: ModuleId) -> Json {
    let found = rows(rig).into_iter().find(|r| r["id"] == module.as_str());
    found.unwrap_or_else(|| panic!("no feature {module}"))
}

/// A rig on the Features page with these states.
pub(super) fn page(states: &[(ModuleId, FeatureState)]) -> SetRig {
    let rig = SetRig::new();
    let feature = |(id, state): &(ModuleId, FeatureState)| Feature {
        id: *id,
        state: *state,
    };
    rig.desk.post(states.iter().map(feature).collect());
    open(&rig);
    rig
}

/// Opens the window on the Features page.
pub(super) fn open(rig: &SetRig) {
    rig.rig.hub.settings_open();
    let (holder, key, section) = features_row();
    rig.go(&section);
    assert!(rig.act(acts::OPEN, holder.as_str(), &key, 0));
}

/// One feature in each state: on, off, kept off, failed, blocked, and waiting for the failed one.
pub(super) fn states() -> [(ModuleId, FeatureState); 6] {
    let [on, off, kept, failed, blocked, waits] = modules();
    [
        (on, FeatureState::On),
        (off, FeatureState::Off),
        (kept, FeatureState::KeptOff),
        (failed, FeatureState::Failed),
        (blocked, FeatureState::Blocked),
        (waits, FeatureState::Waits(failed)),
    ]
}

/// Whether `module`'s row is on, shows its switch and shows Try again.
fn offers(rig: &SetRig, module: ModuleId) -> [bool; 3] {
    let row = row(rig, module);
    ["on", "switch", "retry"].map(|k| row[k].as_bool().unwrap())
}

#[test]
fn each_state_offers_its_switch_and_try_again() {
    let [on, off, kept, failed, blocked, waits] = modules();
    let rig = page(&states());
    assert_eq!(rig.view()["sub"]["id"], "features");
    assert_eq!(rig.view()["pages"], 2, "six features at five a page");
    assert_eq!(offers(&rig, on), [true, true, false]);
    assert_eq!(offers(&rig, off), [false, true, false]);
    assert_eq!(
        offers(&rig, kept),
        [false, false, true],
        "kept off shows Try again"
    );
    assert_eq!(offers(&rig, failed), [true, true, true]);
    assert_eq!(offers(&rig, blocked), [false; 3], "edge 16");
    assert!(rig.act(acts::PAGE, "", "", 1));
    let failed_provider = [true, true, true];
    assert_eq!(
        offers(&rig, waits),
        failed_provider,
        "it offers its failed provider's Try again"
    );
}

#[test]
fn each_state_names_its_reason() {
    let [on, off, kept, failed, blocked, waits] = modules();
    let rig = page(&states());
    let t = en();
    let note = |m: ModuleId| row(&rig, m)["note"].clone();
    assert_eq!([note(on), note(off)], [Json::Null, Json::Null]);
    assert_eq!(note(kept), t.text("set-note.kept-off"));
    assert_eq!(note(failed), t.text("set-note.failed"));
    assert_eq!(note(blocked), t.text("set-note.blocked"));
    assert!(rig.act(acts::PAGE, "", "", 1));
    let named = t.set_waits(&t.name_of("module", failed.as_str()));
    assert_eq!(note(waits), named);
    assert_eq!(
        row(&rig, waits)["name"],
        t.name_of("module", waits.as_str())
    );
}

#[test]
fn each_row_carries_its_features_tile_icon_and_hint() {
    let rig = page(&modules().map(|id| (id, FeatureState::On)));
    let (t, icons) = (en(), kx_theme::Themes::shipped().unwrap().icons.settings);
    for r in rows(&rig) {
        let id = r["id"].as_str().unwrap();
        let icon = icons.features.get(id).unwrap_or(&icons.lists.app);
        assert_eq!(r["icon"], icon.as_str(), "{id}");
        assert_eq!(r["hint"], serde_json::json!(t.set_feature(id)), "{id}");
    }
    let first = icons.features.keys().next().unwrap();
    assert!(
        t.set_feature(first).is_some(),
        "a listed feature has its hint"
    );
}

#[test]
fn try_again_shows_starting_until_the_app_answers() {
    let [_, _, kept, failed, _, waits] = modules();
    let rig = page(&states());
    let t = en();
    let name = |m: ModuleId| t.name_of("module", m.as_str());
    assert!(rig.act(acts::RETRY, failed.as_str(), "", 0));
    let r = row(&rig, failed);
    assert_eq!(
        (&r["starting"], &r["retry"]),
        (&Json::Bool(true), &Json::Bool(false))
    );
    assert_eq!(r["note"], t.set_starting(&name(failed)));
    assert!(
        !rig.act(acts::RETRY, failed.as_str(), "", 0),
        "once at a time"
    );
    assert!(rig.act(acts::RETRY, kept.as_str(), "", 0));
    assert_eq!(row(&rig, kept)["note"], t.set_starting(&name(kept)));
    assert!(rig.act(acts::PAGE, "", "", 1));
    assert!(rig.act(acts::RETRY, waits.as_str(), "", 0));
    assert_eq!(
        row(&rig, waits)["note"],
        t.set_starting(&name(failed)),
        "its provider"
    );
    rig.rig.hub.settings_switched(failed, None);
    let r = row(&rig, waits);
    assert_eq!(
        (&r["starting"], &r["retry"]),
        (&Json::Bool(false), &Json::Bool(true))
    );
    assert!(rig.act(acts::PAGE, "", "", -1));
    assert_eq!(row(&rig, kept)["starting"], true, "until its own answer");
}

#[test]
fn every_posted_feature_is_listed_as_the_desk_decides_what_can_switch() {
    let ids = modules();
    let rig = page(&ids.map(|id| (id, FeatureState::On)));
    let listed: Vec<Json> = rows(&rig).iter().map(|r| r["id"].clone()).collect();
    let want: Vec<Json> = ids[..5].iter().map(|id| Json::from(id.as_str())).collect();
    assert_eq!(listed, want, "the hub hides none itself");
}

#[test]
fn a_switch_or_try_again_asks_the_app() {
    let [on, _, kept, failed, blocked, waits] = modules();
    let rig = page(&states());
    assert!(rig.act(acts::FEATURE, on.as_str(), "", 0));
    assert!(rig.act(acts::RETRY, failed.as_str(), "", 0));
    assert!(
        rig.act(acts::RETRY, kept.as_str(), "", 0),
        "kept off tries again"
    );
    assert!(
        rig.act(acts::RETRY, waits.as_str(), "", 0),
        "a waiting feature tries its provider again"
    );
    assert!(!rig.act(acts::RETRY, on.as_str(), "", 0), "it runs");
    assert!(!rig.act(acts::FEATURE, blocked.as_str(), "", 1), "edge 16");
    assert!(!rig.act(acts::FEATURE, kept.as_str(), "", 1), "no switch");
    let want = [
        Request::SetEnabled {
            module: on,
            on: false,
        },
        Request::Retry(failed),
        Request::SetEnabled {
            module: kept,
            on: true,
        },
        Request::Retry(failed),
    ];
    assert_eq!(
        rig.sent(),
        want,
        "Try again on a waiting row retries its provider"
    );
}

#[test]
fn on_a_section_a_newer_version_saved_no_switch_or_try_again_acts() {
    let [on, _, _, failed, ..] = modules();
    let rig = page(&states());
    rig.desk.newer(features_row().0);
    assert_eq!(rig.view()["readOnly"], true, "plan edge 4");
    assert!(!rig.act(acts::FEATURE, on.as_str(), "", 0));
    assert!(!rig.act(acts::RETRY, failed.as_str(), "", 0));
    assert!(rig.sent().is_empty(), "nothing asked");
}

#[test]
fn a_drain_reads_the_list_again() {
    let [on, ..] = modules();
    let rig = page(&[(on, FeatureState::On)]);
    assert!(rig.act(acts::FEATURE, on.as_str(), "", 0));
    let off = Feature {
        id: on,
        state: FeatureState::Off,
    };
    rig.desk.post(vec![off]);
    rig.view();
    rig.woken();
    rig.rig.hub.settings_drained();
    assert!(rig.woken() > 0);
    assert_eq!(row(&rig, on)["on"], false);
    assert!(rig.act(acts::BACK, "", "", 0));
    assert_eq!(rig.view()["sub"], Json::Null);
}

#[test]
fn a_crash_shows_at_once_in_an_open_window_and_wakes_no_closed_one() {
    let [on, ..] = modules();
    let rig = page(&[(on, FeatureState::On)]);
    rig.view();
    rig.woken();
    rig.desk.post(vec![Feature {
        id: on,
        state: FeatureState::Failed,
    }]);
    rig.rig.hub.notice(Notice::about(keys::SCROLL_POINT, on));
    assert_eq!(rig.woken(), 0, "a plain notice reads nothing again");
    rig.rig.hub.notice(Notice::about(keys::SCROLL_STOPPED, on));
    assert!(rig.woken() > 0);
    assert_eq!(row(&rig, on)["retry"], true, "Try again is there");
    rig.rig.hub.settings_close();
    rig.woken();
    rig.rig.hub.notice(Notice::about(keys::MOUSE_STOPPED, on));
    assert_eq!(rig.woken(), 0, "a closed window reads at its next open");
}

#[test]
fn the_list_is_read_on_open_never_at_the_uis_start() {
    let [on, ..] = modules();
    let rig = page(&[(on, FeatureState::On)]);
    rig.desk.post(vec![Feature {
        id: on,
        state: FeatureState::Off,
    }]);
    let clock = Arc::new(rig.clock.clone());
    rig.rig.hub.settings_attach(rig.desk.clone(), clock);
    assert_eq!(row(&rig, on)["on"], true, "a start's list is not taken");
    rig.rig.hub.settings_open();
    assert_eq!(row(&rig, on)["on"], false);
}
