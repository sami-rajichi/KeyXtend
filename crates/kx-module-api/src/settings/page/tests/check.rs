//! `Page::check` against an owner's defaults, and which rows are live.

use super::*;

mod fit;

/// An owner's defaults, as `[selection]`- and `[keyboard]`-like settings.
const DEFAULTS: &str = r#"
on = true
caret_paste = true
caret_s = 5
copy = true
cut = true
size = 1.0
size_step = 0.05
look = "both"
theme = "native"
check_days = [1, 3, 7]
slow = 3
fast = 10
translate_to = ""
key_apps = ["scrcpy.exe"]
shortcut_pages = [["copy"]]
side = true
"#;

/// A page of `rows`, each a row's fields, all in the Selection section in this order.
fn page(rows: &[&str]) -> Page {
    let one = |(i, fields): (usize, &&str)| {
        format!("[[rows]]\nsection = \"selection\"\norder = {i}\n{fields}\n")
    };
    let text: String = rows.iter().enumerate().map(one).collect();
    Page::parse(&text).unwrap()
}

/// The fields of a row of `kind` keyed `key`, plus `rest`.
fn fields(key: &str, kind: &str, rest: &str) -> String {
    let needs = match kind {
        "number" => "unit = \"count\"\nstep = 1\n",
        "choice" => "choices = [\"both\"]\n",
        "chips" => "choices = [1, 3, 7]\n",
        "page" => "opens = \"parts\"\n",
        "button" => "action = \"backup\"\n",
        _ => "",
    };
    format!("key = \"{key}\"\nkind = \"{kind}\"\n{needs}{rest}")
}

/// Checks `rows` against the defaults.
fn checked(rows: &[&str]) -> Result<(), SettingsError> {
    page(rows).check(&table(DEFAULTS))
}

/// Asserts `rows` fail the check with a reason that names `key`.
fn refused_for(rows: &[&str], key: &str) {
    let refused = checked(rows);
    let named = matches!(&refused, Err(SettingsError::Invalid(why)) if why.contains(key));
    assert!(named, "{key}: {refused:?}");
}

#[test]
fn a_page_whose_keys_ties_and_switches_are_settings_passes() {
    let rows = [
        fields("on", "switch", ""),
        fields("caret_paste", "switch", "under = \"on\""),
        fields("caret_s", "number", "under = \"caret_paste\""),
        fields("size", "number", "").replace("step = 1", "step_key = \"size_step\""),
        fields("look", "choice", ""),
        fields("check_days", "chips", ""),
        fields("fast", "number", "tie = \"slow\""),
        fields("side", "page", "under = \"on\""),
        fields("backup", "button", ""),
        fields("keys", "toggles", "keys = [\"copy\", \"cut\"]"),
        fields("told", "text", "sub = \"about\""),
    ];
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    assert_eq!(checked(&rows), Ok(()));
}

#[test]
fn a_value_row_whose_key_is_not_a_setting_is_refused() {
    for kind in ["switch", "number", "choice", "chips"] {
        refused_for(&[&fields("missing", kind, "")], "missing");
    }
}

#[test]
fn an_under_tie_or_step_key_that_is_not_a_setting_is_refused() {
    let cases = [
        fields("caret_s", "number", "under = \"gone\""),
        fields("fast", "number", "tie = \"gone\""),
        fields("size", "number", "").replace("step = 1", "step_key = \"gone\""),
    ];
    for case in &cases {
        refused_for(&[case], "gone");
    }
}

#[test]
fn a_key_listed_twice_is_refused_toggles_too() {
    let on = fields("on", "switch", "");
    refused_for(&[&on, &on], "on");
    let backup = fields("backup", "button", "");
    refused_for(&[&backup, &backup], "backup");
    let copy = fields("copy", "switch", "");
    let toggles = fields("keys", "toggles", "keys = [\"copy\", \"cut\"]");
    refused_for(&[&copy, &toggles], "copy");
}

#[test]
fn an_under_that_loops_is_refused() {
    let rows = [
        fields("on", "switch", "under = \"caret_paste\""),
        fields("caret_paste", "switch", "under = \"on\""),
    ];
    refused_for(&[&rows[0], &rows[1]], "on");
}

#[test]
fn an_under_held_inside_a_toggles_row_is_refused() {
    let toggles = fields(
        "keys",
        "toggles",
        "keys = [\"copy\", \"cut\"]\nunder = \"on\"",
    );
    let below = fields("caret_paste", "switch", "under = \"copy\"");
    refused_for(&[&toggles, &below], "copy");
    refused_for(&[&below, &toggles], "copy");
}

#[test]
fn a_row_is_live_only_while_every_switch_above_it_is_on() {
    let rows = [
        fields("on", "switch", ""),
        fields("caret_paste", "switch", "under = \"on\""),
        fields("caret_s", "number", "under = \"caret_paste\""),
        fields("look", "choice", "under = \"elsewhere\""),
    ];
    let page = page(&rows.iter().map(String::as_str).collect::<Vec<_>>());
    let live = |text: &str, at: usize| page.live(&page.rows[at], &table(text));
    assert!(live("on = false", 0), "no under: always live");
    assert!(live("on = true\ncaret_paste = true", 2));
    assert!(!live("on = true\ncaret_paste = false", 2));
    assert!(
        !live("on = false\ncaret_paste = true", 2),
        "the switch above the switch counts"
    );
    assert!(
        live("elsewhere = true", 3),
        "an under with no row reads its value"
    );
    assert!(!live("elsewhere = 1", 3), "only a true flag is on");
}

#[test]
fn the_farthest_switch_off_above_a_row_is_the_one_to_turn_on() {
    let rows = [
        fields("on", "switch", ""),
        fields("caret_paste", "switch", "under = \"on\""),
        fields("caret_s", "number", "under = \"caret_paste\""),
    ];
    let page = page(&rows.iter().map(String::as_str).collect::<Vec<_>>());
    let off = |text: &str, at: usize| page.off_above(&page.rows[at], &table(text));
    assert_eq!(off("on = true\ncaret_paste = true", 2), None, "live");
    assert_eq!(
        off("on = true\ncaret_paste = false", 2),
        Some("caret_paste")
    );
    assert_eq!(off("on = false\ncaret_paste = true", 2), Some("on"));
    assert_eq!(off("on = false\ncaret_paste = false", 2), Some("on"));
    assert_eq!(off("on = false", 0), None, "no under");
}

#[test]
fn a_row_under_a_loop_is_never_live() {
    let rows = [
        fields("on", "switch", "under = \"caret_paste\""),
        fields("caret_paste", "switch", "under = \"on\""),
    ];
    let page = page(&[&rows[0], &rows[1]]);
    let values = table("on = true\ncaret_paste = true");
    assert!(!page.live(&page.rows[0], &values));
    assert_eq!(
        page.off_above(&page.rows[0], &values),
        None,
        "no switch to name"
    );
}
