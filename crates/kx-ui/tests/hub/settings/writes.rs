//! Edges 2 and 5: a click shows at once and a burst goes as one write after the quiet, or at once on close; a sent
//! write shows until drained; a refused one keeps the saved value with its reason; `[ui]` writes through its own handle,
//! and a save that failed still holds with no notice of the hub's own.

use super::{SetRig, en, id, one, quiet};
use kx_module_api::HostOs;
use kx_module_api::WriteError;
use kx_module_api::page::Section;
use kx_ui::i18n::keys::{SET_OFF, SET_ON};
use kx_ui::settings_acts as acts;
use kx_ui::{Request, Wake};
use toml::Value;

/// The scroll owner.
fn scroll() -> kx_module_api::ModuleId {
    id("scroll")
}

/// The one request sent since the last read, a write.
fn written(rig: &SetRig) -> (String, toml::Table) {
    let sent = rig.sent();
    let [Request::SetValues { owner, values }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    (owner.as_str().to_owned(), values.clone())
}

#[test]
fn a_burst_of_steps_shows_at_once_and_writes_once_after_the_quiet() {
    let rig = SetRig::new();
    rig.go("scroll");
    rig.woken();
    for want in ["4", "5", "6"] {
        assert!(rig.act(acts::STEP, "scroll", "slow", 1));
        assert_eq!(rig.row("slow")["value"], want, "shown at once");
        rig.pass(quiet() / 2);
        rig.rig.hub.settings_apply();
        assert!(rig.sent().is_empty(), "edge 2: still in the burst");
    }
    assert!(rig.woken() > 0);
    let wait = u64::try_from(rig.rig.hub.settings_wait_ms()).unwrap();
    assert_eq!(wait, quiet() - quiet() / 2);
    rig.pass(wait - 1);
    rig.rig.hub.settings_apply();
    assert_eq!(rig.sent(), []);
    rig.pass(1);
    rig.rig.hub.settings_apply();
    assert_eq!(
        written(&rig),
        ("scroll".into(), one("slow", Value::Integer(6)))
    );
    assert_eq!(rig.rig.hub.settings_wait_ms(), -1, "nothing waits");
}

/// The new-version switch holds a word, whose third reads as off until the user answers (ADR-0111).
#[test]
fn a_switch_over_two_words_shows_on_or_off_and_writes_its_words() {
    let rig = SetRig::new();
    let t = en();
    let row = rig.find("look");
    assert_eq!(
        (&row["kind"], &row["owner"]),
        (&"switch".into(), &"news".into())
    );
    assert_eq!(row["on"], false, "not answered yet");
    for (word, on, shown) in [("on", true, SET_ON), ("off", false, SET_OFF)] {
        assert!(rig.act(acts::FLIP, "news", "look", 0));
        let row = rig.row("look");
        assert_eq!(
            (&row["on"], &row["value"]),
            (&on.into(), &t.text(shown).into())
        );
        rig.pass(quiet());
        rig.rig.hub.settings_apply();
        let want = ("news".into(), one("look", Value::from(word)));
        assert_eq!(written(&rig), want);
        rig.desk.set(id("news"), "look", Value::from(word));
        rig.rig.hub.settings_wrote(id("news"), true);
        rig.rig.hub.settings_drained();
    }
}

#[test]
fn closing_mid_burst_writes_at_once() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.act(acts::FLIP, "scroll", "stop_at_end", 0));
    rig.rig.hub.settings_close();
    assert_eq!(
        written(&rig),
        ("scroll".into(), one("stop_at_end", Value::Boolean(false)))
    );
}

#[test]
fn a_sent_write_shows_until_the_app_drains_it() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.act(acts::STEP, "scroll", "slow", 1));
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    written(&rig);
    assert_eq!(rig.row("slow")["value"], "4", "the desk still has 3");
    rig.desk.set(scroll(), "slow", Value::Integer(4));
    rig.rig.hub.settings_wrote(scroll(), true);
    rig.rig.hub.settings_drained();
    assert_eq!(rig.row("slow")["value"], "4");
    assert_eq!(rig.row("slow")["note"], serde_json::Value::Null);
}

/// After Quit the app's queue takes no write: one sent then is drained at once, so its row shows the saved value.
#[test]
fn a_write_the_ended_queue_refuses_shows_the_saved_value_again() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.rig.hub.quit());
    rig.sent();
    assert!(rig.act(acts::STEP, "scroll", "slow", 1));
    assert_eq!(rig.row("slow")["value"], "4", "shown at once");
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    assert!(rig.sent().is_empty(), "nothing went");
    assert_eq!(rig.row("slow")["value"], "3", "the saved value");
    assert_eq!(rig.rig.hub.settings_wait_ms(), -1, "nothing waits");
}

#[test]
fn a_refused_write_keeps_the_saved_value_and_says_why() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.act(acts::STEP, "scroll", "limit_s", 1));
    assert!(rig.act(acts::STEP, "scroll", "slow", 1));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    written(&rig);
    rig.rig.hub.settings_wrote(scroll(), false);
    let t = en();
    let limit = rig.row("limit_s");
    assert_eq!(limit["value"], "2 min", "the saved value");
    assert_eq!(limit["note"], t.text("set-note.refused"));
    assert_eq!(
        rig.row("slow")["note"],
        t.text("set-note.refused"),
        "4 stays below Fast's 10, so the tie is not why"
    );
    assert!(rig.act(acts::FLIP, "scroll", "stop_at_end", 0));
    assert_eq!(
        rig.row("limit_s")["note"],
        serde_json::Value::Null,
        "a new click clears it"
    );
}

#[test]
fn a_refused_value_that_crosses_its_tie_names_the_tie() {
    let rig = SetRig::new();
    rig.desk.set(scroll(), "slow", Value::Integer(9));
    rig.go("scroll");
    assert!(rig.act(acts::STEP, "scroll", "slow", 1));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    written(&rig);
    rig.rig.hub.settings_wrote(scroll(), false);
    assert_eq!(
        rig.row("slow")["note"],
        "Stays below Fast speed",
        "10 reaches Fast's 10"
    );
}

#[test]
fn a_write_taken_after_a_refused_one_clears_its_reason() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.act(acts::STEP, "scroll", "limit_s", 1));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    assert!(rig.act(acts::STEP, "scroll", "slow", 1));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    assert_eq!(rig.sent().len(), 2, "two writes in flight");
    rig.rig.hub.settings_wrote(scroll(), false);
    assert_eq!(rig.row("limit_s")["note"], en().text("set-note.refused"));
    rig.rig.hub.settings_wrote(scroll(), true);
    assert_eq!(
        rig.row("limit_s")["note"],
        serde_json::Value::Null,
        "M3: the later write was taken"
    );
}

#[test]
fn a_refusal_drained_while_closed_is_gone_at_the_next_open() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.act(acts::STEP, "scroll", "limit_s", 1));
    rig.rig.hub.settings_close();
    written(&rig);
    rig.rig.hub.settings_wrote(scroll(), false);
    rig.rig.hub.settings_open();
    assert_eq!(rig.row("limit_s")["note"], serde_json::Value::Null);
}

#[test]
fn a_drain_with_no_sent_write_keeps_another_owners_refusal() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(rig.act(acts::STEP, "scroll", "limit_s", 1));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    written(&rig);
    rig.rig.hub.settings_wrote(scroll(), false);
    rig.rig.hub.settings_wrote(id("mouse"), false);
    assert_eq!(rig.row("limit_s")["note"], en().text("set-note.refused"));
}

#[test]
fn ui_rows_write_through_the_modules_own_handle_and_apply_live() {
    let rig = SetRig::new();
    rig.go("look");
    rig.rig.wakes();
    assert!(rig.act(acts::PICK, "ui", "mode", 1));
    assert_eq!(rig.row("mode")["value"], en().text("mode.dark"));
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    assert!(rig.sent().is_empty(), "no request for [ui]");
    assert_eq!(
        rig.host.sink.writes(),
        [(kx_ui::ID, one("mode", "dark".into()))]
    );
    assert!(rig.rig.wakes().contains(&Wake::Settings));
    let now = toml::Value::try_from(rig.rig.hub.settings()).unwrap();
    assert_eq!(now["mode"].as_str(), Some("dark"), "applied live");
}

#[test]
fn a_failed_save_holds_the_value_and_the_hub_adds_no_notice() {
    let rig = SetRig::new();
    rig.host.sink.refuse(Some(WriteError::Unsaved));
    rig.go("look");
    assert!(rig.act(acts::PICK, "ui", "mode", 1));
    rig.rig.hub.settings_close();
    rig.rig.hub.settings_open();
    let now = toml::Value::try_from(rig.rig.hub.settings()).unwrap();
    assert_eq!(
        now["mode"].as_str(),
        Some("dark"),
        "edge 5: it holds this run"
    );
    assert_eq!(rig.row("mode")["note"], serde_json::Value::Null);
    assert!(
        rig.rig.hub.take_notices().is_empty(),
        "the kernel says it once, not the hub"
    );
}

#[test]
fn a_refused_ui_write_keeps_the_saved_value_with_its_reason() {
    let rig = SetRig::new();
    rig.host.sink.refuse(Some(WriteError::Refused(kx_ui::ID)));
    rig.go("look");
    assert!(rig.act(acts::PICK, "ui", "mode", 1));
    rig.pass(quiet());
    rig.rig.hub.settings_apply();
    let mode = rig.row("mode");
    assert_eq!(
        mode["value"],
        en().set_choice(Section::Look, "mode", "auto")
    );
    assert_eq!(mode["note"], en().text("set-note.refused"));
}

#[test]
fn a_language_change_rewords_the_open_window() {
    let mut rig = SetRig::new();
    rig.go("scroll");
    rig.view();
    rig.lang("fr");
    assert!(rig.woken() > 0);
    let fr = kx_ui::I18n::new(kx_ui::find("fr").unwrap(), HostOs::Windows);
    let title = fr.set_section(Section::Scroll);
    assert_eq!(rig.view()["title"], title);
}

#[test]
fn a_bad_click_changes_nothing() {
    let rig = SetRig::new();
    rig.go("scroll");
    assert!(!rig.act("nonsense", "scroll", "slow", 1), "an unknown kind");
    assert!(
        !rig.act(acts::STEP, "scroll", "slow", 0),
        "a step needs a way"
    );
    assert!(!rig.act(acts::PICK, "ui", "mode", -1), "a place below 0");
    assert!(!rig.act(acts::PICK, "ui", "mode", 9), "no such choice");
    assert!(!rig.act(acts::STEP, "nobody", "slow", 1), "no such owner");
    assert!(!rig.act(acts::SECTION, "", "nowhere", 0), "no such section");
    rig.rig.hub.settings_close();
    assert_eq!(rig.sent(), []);
    assert_eq!(rig.host.sink.writes(), []);
}
