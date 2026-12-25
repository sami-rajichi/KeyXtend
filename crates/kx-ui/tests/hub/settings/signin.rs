//! Start at sign-in on Features and system (ADR-0110): the switch shows the system's own entry with the setting, a
//! click adds or removes the person's own entry, and an off made in the system's own page is told and never undone.

use super::{SetRig, id};
use kx_module_api::HostOs;
use kx_module_api::page::SIGN_IN;
use kx_platform::ui::{SignIn, UiError};
use kx_platform_fake::SignInCall::{Add, Remove};
use kx_ui::Request;
use kx_ui::i18n::keys::{SET_SIGN_IN_OFF, SET_SIGN_IN_REFUSED};
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;

/// The kernel, which owns the row.
const OWNER: &str = "kernel";

/// The window on the row's page, over a system holding the installer's entry when `whole`.
fn rig(whole: bool) -> SetRig {
    let r = SetRig::new();
    r.rig.sign_in.install(whole);
    r.rig.hub.settings_open();
    r.go("system");
    r
}

/// Clicks the switch.
fn flip(r: &SetRig) -> bool {
    r.act(acts::FLIP, OWNER, SIGN_IN, 0)
}

/// Whether the switch shows on, and the row's note.
fn shown(r: &SetRig) -> (bool, Json) {
    let row = r.row(SIGN_IN);
    assert_eq!(
        (&row["kind"], &row["live"]),
        (&"switch".into(), &true.into())
    );
    (row["on"] == true, row["note"].clone())
}

/// The values the hub sent once every write is due.
fn written(r: &SetRig) -> Vec<bool> {
    r.rig.hub.settings_close();
    let on = |request: Request| match request {
        Request::SetValues { owner, values } if owner.as_str() == OWNER => {
            values.get(SIGN_IN).and_then(toml::Value::as_bool)
        }
        _ => None,
    };
    r.sent().into_iter().filter_map(on).collect()
}

/// The text of `key` on the rig's Windows, in English.
fn text(key: &str) -> Json {
    let en = kx_ui::I18n::new(kx_ui::find("en").unwrap(), HostOs::Windows);
    en.text(key).into()
}

#[test]
fn it_is_the_first_row_and_on_with_the_installers_entry() {
    let r = rig(true);
    assert_eq!(r.view()["rows"][0]["key"], SIGN_IN);
    assert_eq!(shown(&r), (true, Json::Null));
}

/// A portable folder or a build nobody installed has no entry, though the setting is on by default.
#[test]
fn with_no_entry_it_is_off_and_nothing_is_added_by_itself() {
    let r = rig(false);
    assert_eq!(shown(&r), (false, Json::Null));
    assert_eq!(r.rig.sign_in.calls(), []);
}

#[test]
fn a_click_to_on_adds_the_persons_entry_and_a_click_to_off_removes_it() {
    let r = rig(false);
    assert!(flip(&r));
    assert_eq!(shown(&r), (true, Json::Null));
    assert_eq!(r.rig.sign_in.calls(), [Add]);
    assert!(flip(&r));
    assert_eq!(shown(&r), (false, Json::Null));
    assert_eq!(r.rig.sign_in.calls(), [Add, Remove]);
    assert_eq!(written(&r), [false], "the setting was on already");
}

#[test]
fn with_the_installers_entry_the_setting_alone_turns_it_off_and_on() {
    let r = rig(true);
    assert!(flip(&r));
    assert_eq!(shown(&r), (false, Json::Null));
    assert!(flip(&r));
    assert_eq!(shown(&r), (true, Json::Null));
    assert_eq!(r.rig.sign_in.calls(), [Remove], "no second entry is added");
    assert_eq!(written(&r), [true]);
}

#[test]
fn an_off_in_the_systems_page_is_told_and_never_undone() {
    let r = rig(true);
    r.rig.sign_in.turn_off(true);
    r.rig.hub.settings_open();
    let off = (false, text(SET_SIGN_IN_OFF));
    assert_eq!(shown(&r), off);
    assert!(flip(&r), "it asks the system again");
    assert_eq!(shown(&r), off);
    assert_eq!(r.rig.sign_in.calls(), [], "no entry is added or removed");
    r.rig.sign_in.turn_off(false);
    assert!(flip(&r));
    assert_eq!(shown(&r), (true, Json::Null), "turned on there meanwhile");
    assert!(written(&r).is_empty(), "the setting stayed on");
}

#[test]
fn coming_back_to_the_section_reads_the_system_again() {
    let r = rig(true);
    r.rig.sign_in.turn_off(true);
    assert!(shown(&r).0, "not read yet");
    r.go("look");
    r.go("system");
    assert!(!shown(&r).0);
}

/// A refused change, as the fake gives it.
const NO: Option<UiError> = Some(UiError::Refused(5));

#[test]
fn a_refused_entry_is_told_on_the_row_and_changes_no_setting() {
    let r = rig(false);
    r.rig.sign_in.set_stuck(NO);
    assert!(flip(&r));
    assert_eq!(shown(&r), (false, text(SET_SIGN_IN_REFUSED)));
    assert_eq!(written(&r), [] as [bool; 0]);
}

/// The setting alone ends a start that gives the flag, so a person's entry that will not go does no harm.
#[test]
fn an_entry_with_the_flag_that_will_not_go_still_ends_by_the_setting() {
    let r = rig(true);
    r.rig.sign_in.set_stuck(NO);
    assert!(flip(&r));
    assert_eq!(shown(&r), (false, Json::Null));
    assert_eq!(written(&r), [false]);
}

/// The window opened again on the row's page, as after the system or the person changed an entry elsewhere.
fn reopened(r: &SetRig) -> (bool, Json) {
    r.rig.hub.settings_open();
    r.go("system");
    shown(r)
}

/// macOS's login item and an entry a person added in their desktop's own page give no flag, so the keyboard starts
/// though the setting is off.
#[test]
fn an_entry_without_the_flag_shows_on_whatever_the_setting_is() {
    let r = rig(true);
    assert!(flip(&r));
    assert_eq!(shown(&r), (false, Json::Null));
    r.rig.sign_in.set_plain(true);
    assert_eq!(reopened(&r), (true, Json::Null));
}

#[test]
fn an_entry_without_the_flag_stays_on_with_the_refusal_until_it_goes() {
    let r = rig(false);
    r.rig.sign_in.add().unwrap();
    r.rig.sign_in.set_plain(true);
    r.rig.sign_in.set_stuck(NO);
    assert_eq!(reopened(&r), (true, Json::Null));
    for _ in 0..2 {
        assert!(flip(&r));
        assert_eq!(shown(&r), (true, text(SET_SIGN_IN_REFUSED)));
    }
    r.rig.sign_in.set_stuck(None);
    assert!(flip(&r));
    assert_eq!(shown(&r), (false, Json::Null), "gone now");
    assert_eq!(written(&r), [false]);
    assert!(!r.rig.sign_in.has_own());
}

/// An entry for the whole PC is not the person's to remove, and without the flag no setting ends its start.
#[test]
fn a_whole_pc_entry_without_the_flag_says_it_will_not_go() {
    let r = rig(true);
    r.rig.sign_in.set_plain(true);
    assert_eq!(reopened(&r), (true, Json::Null));
    assert!(flip(&r));
    assert_eq!(shown(&r), (true, text(SET_SIGN_IN_REFUSED)));
}

/// Where the system tells nothing, an entry may still start the keyboard, so each click writes the setting it obeys.
#[test]
fn a_system_that_will_not_tell_shows_the_setting_and_its_clicks_change_it() {
    for first in [false, true] {
        let r = rig(true);
        if !first {
            assert!(flip(&r));
        }
        r.rig.sign_in.set_error(NO);
        let said = |on| (on, text(SET_SIGN_IN_REFUSED));
        assert_eq!(reopened(&r), said(first), "the setting's own");
        assert!(flip(&r));
        assert_eq!(shown(&r), said(!first));
        assert_eq!(r.rig.sign_in.calls(), [Remove], "off asks blindly");
        assert_eq!(written(&r).last(), Some(&!first));
    }
}

#[test]
fn a_section_a_newer_version_saved_changes_neither_setting_nor_entry() {
    let r = rig(false);
    r.desk.newer(id(OWNER));
    assert!(!flip(&r));
    assert_eq!(r.rig.sign_in.calls(), []);
    assert_eq!(written(&r), [] as [bool; 0]);
}
