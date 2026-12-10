//! Edge 1: a row's range is what minus and plus really reach through the owner's check, its tied row moved to each end;
//! a step the tie stops dims and names the tied row; a whole number reads as its float default.

use super::{SetRig, en, id, real, sane};
use crate::rule::scroll;
use kx_module_api::page::{Control, Section};
use kx_ui::i18n::keys::{SET_MINUS, SET_PLUS};
use kx_ui::settings_acts as acts;
use kx_ui::{I18n, Request};
use toml::{Table, Value};

/// The scroll page with slow and fast set, checked as the scroll module's rule does.
fn speeds(slow: i64, fast: i64) -> SetRig {
    let rig = SetRig::over(real(), scroll(sane(&real())));
    rig.desk.set(id("scroll"), "slow", Value::Integer(slow));
    rig.desk.set(id("scroll"), "fast", Value::Integer(fast));
    rig.go("scroll");
    rig
}

/// "Stays above" or "Stays below" the row named `key` on the Scroll page.
fn about(t: &I18n, note: &str, key: &str) -> String {
    t.set_about(note, &t.set_name(Section::Scroll, key))
}

#[test]
fn a_range_is_found_by_trying_steps_with_the_tied_row_at_each_end() {
    let rig = speeds(3, 10);
    let slow = rig.row("slow");
    assert_eq!(slow["value"], "3");
    assert_eq!(
        slow["range"], "1 – 20",
        "fast at its top lets slow reach 20"
    );
    assert_eq!(slow["steps"]["low"], false);
    assert_eq!(slow["steps"]["high"], false);
    assert_eq!(
        rig.row("fast")["range"],
        "2 – 40",
        "slow at its bottom lets fast reach 2"
    );
}

#[test]
fn a_step_the_tie_stops_dims_and_names_the_tied_row() {
    let rig = speeds(9, 10);
    let t = en();
    let slow = rig.row("slow");
    assert_eq!(slow["steps"]["high"], true, "plus dims");
    assert_eq!(slow["steps"]["tie"], about(&t, "set-note.below", "fast"));
    let fast = rig.row("fast");
    assert_eq!(fast["steps"]["low"], true, "minus dims");
    assert_eq!(fast["steps"]["tie"], "Stays above Slow speed");
    assert!(
        !rig.act(acts::STEP, "scroll", "slow", 1),
        "the dimmed step does nothing"
    );
}

#[test]
fn a_row_at_its_own_end_dims_with_no_tie_note() {
    let rig = speeds(1, 10);
    let slow = rig.row("slow");
    assert_eq!(slow["steps"]["low"], true);
    assert_eq!(slow["steps"]["tie"], serde_json::Value::Null);
    assert_eq!(slow["steps"]["minus"], "Decrease Slow speed");
}

#[test]
fn a_whole_number_steps_as_its_float_default() {
    let rig = SetRig::new();
    rig.desk.set(id("keyboard"), "size", Value::Integer(1));
    assert_eq!(rig.find("size")["value"], "100%");
    assert!(rig.act(acts::STEP, "keyboard", "size", 1));
    rig.rig.hub.settings_close();
    let sent = rig.sent();
    let [Request::SetValues { values, .. }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    assert_eq!(values.get("size"), Some(&Value::Float(1.05)));
}

#[test]
fn a_reset_button_writes_the_default_of_the_key_its_page_names() {
    let found = real().into_iter().find_map(|o| {
        let page = o.page.as_ref()?;
        let row = page
            .rows
            .iter()
            .find(|r| matches!(r.control, Control::Button(_)) && r.resets.is_some())?;
        Some((
            o.owner,
            row.key.clone(),
            row.resets.clone()?,
            o.defaults.clone(),
        ))
    });
    let (owner, button, key, defaults) = found.expect("a page names the key its button resets");
    let default = defaults[&key].clone();
    let rig = SetRig::new();
    rig.desk
        .set(owner, &key, Value::Float(default.as_float().unwrap() * 1.5));
    rig.find(&button);
    assert!(rig.act(acts::PRESS, owner.as_str(), &button, 0));
    rig.rig.hub.settings_close();
    let want = [Request::SetValues {
        owner,
        values: Table::from_iter([(key, default)]),
    }];
    assert_eq!(rig.sent(), want);
}

#[test]
fn a_number_with_no_value_dims_both_ends_and_still_names_them() {
    let mut owners = real();
    let scroll = owners.iter_mut().find(|o| o.owner == id("scroll")).unwrap();
    scroll.values.remove("slow");
    scroll.defaults.remove("slow");
    let rule = sane(&owners);
    let rig = SetRig::over(owners, rule);
    rig.go("scroll");
    let steps = rig.row("slow")["steps"].clone();
    let dim = serde_json::Value::Bool(true);
    assert_eq!((&steps["low"], &steps["high"]), (&dim, &dim));
    let t = en();
    let name = t.set_name(Section::Scroll, "slow");
    assert_eq!(steps["minus"], t.set_about(SET_MINUS, &name));
    assert_eq!(steps["plus"], t.set_about(SET_PLUS, &name));
}
