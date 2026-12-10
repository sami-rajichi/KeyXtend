//! Tests of `g7 keyxtend`'s plan over fakes: the visits in each language, the judgement, and that every path leaves
//! the field, closes Settings and puts the owner's layout back.

use std::panic::{AssertUnwindSafe, catch_unwind};

use kx_module_api::ports::BASE_DPI;

use super::*;

mod fakes;
mod place;

use fakes::{AR, EN, Log, OWNER, passing, place, session, shipped, visit_steps};

/// Word prediction's rows, where Email endings sits, and kx-ui's `[ui] page_rows` range.
const PREDICT_PAGE: &str = include_str!("../../../../crates/kx-mod-predict/settings-page.toml");
const UI_SETTINGS: &str = include_str!("../../../../crates/kx-ui/src/settings.rs");

/// The run's `pass` and its `key`, side by side.
fn two(v: &Value, key: &str) -> (Value, Value) {
    (v["pass"].clone(), v[key].clone())
}

/// How many times `log` holds `step`.
fn count(log: &Log, step: &str) -> usize {
    log.borrow().iter().filter(|s| *s == step).count()
}

#[test]
fn a_run_visits_settings_in_each_language_and_types_only_in_the_right_to_left_one() {
    let (g, log) = (shipped(), Log::default());
    let (own, s) = (session(&log, &[]), passing(&log, &g));
    let v = gate(&own, &s, &g, [EN, AR]).expect("runs");
    assert_eq!(v["pass"], json!(true), "{v}");
    let kept = (v["layout_back"].clone(), v["settings_kept"].clone());
    assert_eq!(kept, (json!(true), json!(true)));
    let mut want = vec!["saved".to_string(), "target".into(), format!("ask {EN}")];
    want.extend(visit_steps(&g, false));
    want.extend(["front".to_string(), format!("ask {AR}")]);
    want.extend(visit_steps(&g, true));
    want.extend(["untarget", "target"].map(String::from));
    want.extend([format!("ask {OWNER}"), "untarget".into(), "saved".into()]);
    assert_eq!(*log.borrow(), want);
    assert_eq!(own.now.get(), Some(OWNER));
}

#[test]
fn a_part_that_moved_in_arabic_fails_and_is_named() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    s.boxes[1][0] = Some(place(9));
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "moved"), (json!(false), json!([g.places[0]])));
}

#[test]
fn a_part_missing_in_arabic_is_named_as_moved() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    s.boxes[1][1] = None;
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "moved"), (json!(false), json!([g.places[1]])));
}

#[test]
fn the_tolerance_is_in_logical_pixels_so_it_grows_with_settings_dpi() {
    let (g, log) = (shipped(), Log::default());
    let shift = |s: &mut fakes::Fake<'_>, by: i32| {
        let r = s.boxes[1][0].as_mut().expect("a box");
        (r.left, r.right) = (r.left + by, r.right + by);
    };
    let past = i32::try_from(g.place_px).expect("small") + 1;
    let mut s = passing(&log, &g);
    shift(&mut s, past);
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(v["pass"], json!(false), "past it at 100 %: {v}");
    let log = Log::default();
    let mut s = passing(&log, &g);
    s.dpi = BASE_DPI * 3 / 2;
    shift(&mut s, past);
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(v["pass"], json!(true), "within it at 150 %: {v}");
}

#[test]
fn a_caret_inside_a_letter_or_a_word_not_held_fails() {
    let (g, log) = (shipped(), Log::default());
    let mut inside = passing(&log, &g);
    let after_fatha = inside.caret.iter().position(|&c| c == 2);
    inside.caret[after_fatha.expect("the stop after meem's fatha")] = 1;
    let v = gate(&session(&log, &[]), &inside, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "reads_rtl"), (json!(false), json!(true)), "{v}");
    let log = Log::default();
    let mut lost = passing(&log, &g);
    lost.held = false;
    let v = gate(&session(&log, &[]), &lost, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "typed_ok"), (json!(false), json!(false)));
}

#[test]
fn a_caret_that_moves_as_left_to_right_text_fails() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    let end = g.word.encode_utf16().count();
    s.caret = s.caret.iter().map(|&c| end - c).collect();
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "reads_rtl"), (json!(false), json!(false)));
}

#[test]
fn settings_in_another_layout_types_nothing_and_says_why() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    s.layout = Some(EN);
    let e = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect_err("another layout");
    let back = e.contains("layout is back");
    assert!(e.starts_with(OTHER_LAYOUT) && back, "{e}");
    assert_eq!(count(&log, "type"), 0, "nothing typed");
}

/// The rows of Word prediction's main page, in order.
fn predict_rows() -> Vec<String> {
    let page: toml::Table = PREDICT_PAGE.parse().expect("parses");
    let mut rows: Vec<_> = page["rows"].as_array().expect("rows").iter().collect();
    rows.retain(|r| r.get("advanced").is_none_or(|a| a.as_bool() == Some(false)));
    rows.sort_by_key(|r| r["order"].as_integer());
    let one_slot = rows.iter().all(|r| r.get("style").is_none());
    assert!(one_slot, "no cards, so each row takes one slot");
    let key = |r: &&toml::Value| r["key"].as_str().expect("a key").to_owned();
    rows.iter().map(key).collect()
}

/// The fewest and most rows kx-ui puts on a page, as `[ui] page_rows` allows.
fn page_rows() -> (usize, usize) {
    let line = UI_SETTINGS.lines().find(|l| l.contains("const PAGE_ROWS"));
    let range = line.and_then(|l| l.split("= ").nth(1)).expect("PAGE_ROWS");
    let ends = range.trim_end_matches(';').split_once("..=");
    let number = |n: &str| n.parse().expect("a count");
    ends.map(|(low, high)| (number(low), number(high)))
        .expect("a range")
}

#[test]
fn the_email_endings_row_is_found_on_its_page_at_every_page_rows() {
    let g = shipped();
    let row = g.path.iter().find(|id| id.starts_with("settings.row."));
    let row = row.expect("the path presses a row").clone();
    let key = row.rsplit('.').next().expect("a key");
    let at = predict_rows().iter().position(|k| k == key);
    let at = at.expect("listed");
    let (low, high) = page_rows();
    for per in low..=high {
        let log = Log::default();
        let mut s = passing(&log, &g);
        s.paged = vec![(row.clone(), at / per)];
        let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
        assert_eq!(v["pass"], json!(true), "{per} a page: {v}");
        let turns = count(&log, &format!("press {}", g.next));
        assert_eq!(turns, 2 * (at / per), "{per} a page");
    }
}

#[test]
fn a_part_past_the_last_page_fails_and_says_how_far_it_looked() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    s.paged = vec![(g.path[1].clone(), g.pages)];
    let e = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect_err("never found");
    assert!(e.contains(&format!("{} pages", g.pages)), "{e}");
    assert_eq!(count(&log, &format!("press {}", g.next)), g.pages - 1);
}

#[test]
fn a_part_missing_from_a_page_without_a_next_one_names_both() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    let never = g.pages + 1;
    s.paged = vec![(g.path[1].clone(), never), (g.next.clone(), never)];
    let e = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect_err("one page only");
    let both = e.contains(&g.next) && e.contains(&format!("{} was not on page 1", g.path[1]));
    assert!(both && e.contains("layout is back"), "{e}");
}

#[test]
fn a_visit_that_breaks_at_any_step_leaves_the_field_closes_settings_and_puts_the_layout_back() {
    let g = shipped();
    let steps = ["open", "reads", "press", "wait", "boxes", "type", "caret"];
    for fail in steps.into_iter().chain(["grab", "restore", "close"]) {
        let log = Log::default();
        let own = session(&log, &[]);
        let mut s = passing(&log, &g);
        s.fail = Some(fail);
        let e = gate(&own, &s, &g, [EN, AR]).expect_err(fail);
        let named = e.starts_with(&format!("{fail} failed"));
        assert!(named && e.contains("layout is back"), "{fail}: {e}");
        assert_eq!(own.now.get(), Some(OWNER), "{fail}");
        let opened = s.visits.get();
        assert_eq!(count(&log, "close"), opened, "{fail}: all closed");
        assert_eq!(count(&log, "late"), usize::from(fail == "open"), "{fail}");
        assert_eq!(s.field.get(), fail == "restore", "{fail}: field left");
        assert_eq!(count(&log, "untarget"), 2, "{fail}: targets closed");
        let last = log.borrow().last().cloned();
        assert_eq!(last.as_deref(), Some("saved"), "{fail}");
    }
}

#[test]
fn a_panic_while_typing_still_leaves_the_field_closes_settings_and_puts_the_layout_back() {
    let (g, log) = (shipped(), Log::default());
    let own = session(&log, &[]);
    let mut s = passing(&log, &g);
    s.panic = Some("type");
    let caught = catch_unwind(AssertUnwindSafe(|| gate(&own, &s, &g, [EN, AR])));
    assert!(caught.is_err(), "the panic goes on");
    assert_eq!(own.now.get(), Some(OWNER));
    let log = log.borrow();
    let typed = log.iter().position(|s| s == "type").expect("it typed");
    let after: Vec<&str> = log[typed + 1..].iter().map(String::as_str).collect();
    let cancel = format!("restore {}", g.cancel[0]);
    let left = after.starts_with(&[cancel.as_str()]);
    assert!(left && after.contains(&"close"), "{after:?}");
    // The put-back's target-window closes; the first one closes when the put-back's starts.
    let ask = format!("ask {OWNER}");
    let put_back = after.ends_with(&["target", ask.as_str(), "untarget"]);
    assert!(put_back, "{after:?}");
}

#[test]
fn saved_settings_that_differ_after_the_run_fail_it() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    s.saved[1] = Ok(Some(toml::Table::new()));
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "settings_kept"), (json!(false), json!(false)));
    assert_eq!(v["settings_note"], json!(CHANGED));
    let log = Log::default();
    let mut broke = passing(&log, &g);
    broke.saved[1] = Ok(Some(toml::Table::new()));
    broke.fail = Some("boxes");
    let e = gate(&session(&log, &[]), &broke, &g, [EN, AR]).expect_err("broke");
    assert!(e.contains(CHANGED), "{e}");
}

#[test]
fn saved_settings_that_cannot_be_read_after_are_named_never_called_a_change() {
    let (g, log) = (shipped(), Log::default());
    let mut s = passing(&log, &g);
    s.saved[1] = Err("the file is locked".into());
    let v = gate(&session(&log, &[]), &s, &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "settings_kept"), (json!(false), Value::Null));
    let note = v["settings_note"].as_str().unwrap_or_default();
    assert!(note.starts_with(UNREAD) && note.contains("locked"), "{v}");
    let log = Log::default();
    let mut broke = passing(&log, &g);
    (broke.saved[1], broke.fail) = (Err("the file is locked".into()), Some("boxes"));
    let e = gate(&session(&log, &[]), &broke, &g, [EN, AR]).expect_err("broke");
    assert!(e.contains(UNREAD) && !e.contains(CHANGED), "{e}");
}

#[test]
fn a_layout_that_did_not_come_back_fails_the_run_and_one_never_switched_changes_nothing() {
    let (g, log) = (shipped(), Log::default());
    let v = gate(&session(&log, &[OWNER]), &passing(&log, &g), &g, [EN, AR]).expect("runs");
    assert_eq!(two(&v, "layout_back"), (json!(false), json!(false)));
    let log = Log::default();
    let s = passing(&log, &g);
    let e = gate(&session(&log, &[EN]), &s, &g, [EN, AR]).expect_err("no switch");
    assert!(e.contains("refused"), "{e}");
    assert_eq!(s.visits.get(), 0, "Settings never opened");
}

#[test]
fn a_switch_to_arabic_refused_or_a_front_that_fails_still_closes_and_puts_back() {
    let g = shipped();
    for front in [true, false] {
        let log = Log::default();
        let refuses: &[LayoutId] = if front { &[] } else { &[AR] };
        let mut own = session(&log, refuses);
        own.no_front = front;
        let s = passing(&log, &g);
        let e = gate(&own, &s, &g, [EN, AR]).expect_err("broke between the visits");
        assert!(e.contains("layout is back"), "{e}");
        assert_eq!(own.now.get(), Some(OWNER));
        assert_eq!((s.visits.get(), count(&log, "close")), (1, 1), "{e}");
        assert_eq!(count(&log, "untarget"), 2, "{e}");
    }
}

#[test]
fn a_target_window_that_will_not_start_changes_nothing_and_names_no_other_gate() {
    let (g, log) = (shipped(), Log::default());
    let mut own = session(&log, &[]);
    own.no_start = true;
    let s = passing(&log, &g);
    let e = gate(&own, &s, &g, [EN, AR]).expect_err("no target-window");
    assert!(e.contains("nothing changed") && !e.contains("G8"), "{e}");
    assert_eq!(s.visits.get(), 0);
}
