//! Tests that a scene's steps go out in order on the made-up stage and leave their times behind.

use super::*;

mod fake;

use fake::HOLD;
pub use fake::{Fake, START, hold, scene};

#[test]
fn the_steps_go_out_in_the_tables_order() {
    let mut stage = Fake::new("en");
    let take = play(&hold(), &mut stage, false).expect("played");
    let file = Spot::Thing("file".into());
    let sheet = stage.dry.desks[0].1.sheet_of(&file).expect("a sheet");
    let tip = area::point(sheet, [0.56, 0.5]);
    let row = stage.dry.desk().whole_of(&Spot::Row(0)).expect("a row");
    let on = area::point(row, [0.4, 0.55]);
    let want = [
        "rclick true".to_string(),
        format!("go {} {}", tip.x, tip.y),
        "still".into(),
        "press".into(),
        "Menu".into(),
        "still".into(),
        "release".into(),
        format!("go {} {}", on.x, on.y),
        "still".into(),
    ];
    assert_eq!(stage.said, want);
    assert_eq!(take.pressed_at, Some(tip));
}

#[test]
fn it_leaves_the_times_of_the_press_the_menu_the_marks_and_the_end() {
    let mut stage = Fake::new("en");
    let take = play(&hold(), &mut stage, false).expect("played");
    let c = &take.clocks;
    let pressed = c.pressed_us.expect("a press");
    assert_eq!(c.clicked_us, Some(pressed + HOLD));
    assert_eq!(
        take.from_us,
        Some(pressed),
        "the film starts right before the press"
    );
    assert_eq!(c.marks.get("on-open"), Some(&c.end_us));
    assert_eq!(
        take.looks.len(),
        6,
        "at the start, each rest, the mark and the end"
    );
}

#[test]
fn a_part_of_the_app_is_where_it_was_last_seen_by_then() {
    let mut stage = Fake::new("en");
    let take = play(&hold(), &mut stage, false).expect("played");
    let badge = |t| take.app(&Spot::Badge, t).map(|r| r.x);
    let press = take.pressed_at.expect("a press").x;
    assert_eq!(badge(START), None, "it came after the scene began");
    let pressed = take.clocks.pressed_us.expect("a press");
    assert_eq!(badge(pressed), Some(press + 36), "16 units at 2.25");
    assert_eq!(
        badge(take.clocks.end_us),
        Some(stage.dry.at.x + 36),
        "it went along to the row"
    );
    assert_eq!(
        take.read(&Spot::Badge, pressed).map(|r| r.x),
        Some(press + 36)
    );
    assert_eq!(
        take.app(&Spot::Keyboard, 0),
        None,
        "no picture of the scene names it"
    );
}

#[test]
fn a_part_that_nothing_names_lies_where_the_theme_puts_it_and_counts_as_unread() {
    let mut stage = Fake::new("en");
    stage.mute = true;
    let take = play(&hold(), &mut stage, false).expect("played");
    let pressed = take.clocks.pressed_us.expect("a press");
    assert!(take.app(&Spot::Badge, pressed).is_some());
    assert_eq!(take.read(&Spot::Badge, pressed), None);
}

#[test]
fn the_badge_is_not_there_while_the_pointer_lies_over_a_window_of_the_app() {
    let scene = scene("rclick-key");
    for mute in [false, true] {
        let mut stage = Fake::of(&scene, "en").0;
        stage.mute = mute;
        let take = play(&scene, &mut stage, false).expect("played");
        assert!(stage.dry.badge().is_some(), "the app still names it");
        let end = take.look(take.clocks.end_us).expect("a look");
        assert!(!end.parts.contains_key(&Spot::Badge), "but shows none");
    }
}

#[test]
fn a_part_that_went_is_no_longer_where_it_was() {
    let at = Seen {
        at: area::rect(1, 2, 3, 4),
        read: true,
    };
    let look = |at_us, parts: BTreeMap<Spot, Seen>| Look {
        at_us,
        parts,
        ..Look::default()
    };
    let take = Take {
        looks: vec![
            look(1, [(Spot::Badge, at)].into()),
            look(5, BTreeMap::new()),
        ],
        ..Take::default()
    };
    assert_eq!(
        [0, 1, 4, 5].map(|t| take.app(&Spot::Badge, t).is_some()),
        [true, true, true, false]
    );
    let badge = |l: &Look| l.parts.contains_key(&Spot::Badge);
    assert_eq!(take.without(9, badge), Some(5));
    assert_eq!(take.without(4, badge), None, "every look by then found it");
}

#[test]
fn the_run_ends_between_two_steps_once_it_must() {
    let mut stage = Fake::new("en");
    stage.ends = Some(3);
    let why = play(&hold(), &mut stage, false).expect_err("ended");
    assert!(why.contains("took the mouse"), "{why}");
    assert_eq!(stage.said.len(), 3, "nothing more goes out");
}

/// A way to `at` on `to`, and `by` from there.
fn way(to: Spot, at: [f64; 2], by: [f64; 2]) -> Go {
    Go {
        to,
        at,
        by,
        rtl: None,
    }
}

#[test]
fn a_step_to_what_does_not_show_says_which() {
    let mut scene = hold();
    scene.steps = vec![Step::Go(way(Spot::Menu, [0.5, 0.5], [0.0; 2]))];
    let why = play(&scene, &mut Fake::new("en"), false).expect_err("no menu");
    assert!(
        why.contains("scene menu") && why.contains("does not show"),
        "{why}"
    );
}

#[test]
fn a_way_to_a_part_of_the_app_waits_until_it_shows() {
    let settings = scene("settings");
    let (mut stage, rtl, rig) = Fake::of(&settings, "fr");
    let line = Spot::Part("settings.rail.look".into());
    let to = way(line.clone(), [0.5, 0.5], [0.0; 2]);
    let why = go(&to, &mut stage, rtl).expect_err("Settings is not open");
    assert!(why.contains("would not come"), "{why}");
    assert_eq!(stage.said, [format!("{:?}", Until::Shows(line.clone()))]);
    play(&settings, &mut stage, rtl).expect("played");
    stage.said.clear();
    let at = go(&to, &mut stage, rtl).expect("it shows");
    assert_eq!(stage.said, [format!("go {} {}", at.x, at.y)], "no wait");
    let window = rig.place.settings.as_ref().expect("a window").at;
    assert!(area::over(window, at));
}

#[test]
fn a_text_is_met_at_its_own_start_and_a_way_beside_a_thing_is_mirrored() {
    let r = area::rect(100, 10, 40, 20);
    let end = |go: &Go, rtl| target(r, go.land(rtl), 2.0).x;
    let text = way(Spot::Span, [0.0, 0.5], [0.0; 2]);
    assert_eq!((end(&text, false), end(&text, true)), (100, 139));
    let menu = way(Spot::Menu, [0.0, 0.5], [0.0; 2]);
    assert_eq!(end(&menu, true), 100, "only a text turns");
    let mut beside = way(Spot::Old, [0.5, 0.5], [30.0, 0.0]);
    assert_eq!((end(&beside, false), end(&beside, true)), (180, 60));
    beside.rtl = Some(crate::shots::table::Land {
        at: [0.5, 0.5],
        by: [-50.0, 0.0],
    });
    assert_eq!((end(&beside, false), end(&beside, true)), (180, 20));
    let part = way(
        Spot::Part("clip.delete-all".into()),
        [1.0, 0.5],
        [-9.0, 0.0],
    );
    let ends = (end(&part, false), end(&part, true));
    assert_eq!(ends, (121, 121), "the app's parts keep their sides");
}

#[test]
fn a_way_to_a_part_of_the_app_must_end_on_it() {
    let (mut stage, ..) = Fake::of(&scene("settings"), "ar");
    let key = |by| way(Spot::Id("settings".into()), [1.0, 0.5], [by, 0.0]);
    assert!(go(&key(-9.0), &mut stage, true).is_ok());
    stage.said.clear();
    let why = go(&key(9.0), &mut stage, true).expect_err("beside it");
    assert!(why.contains("beside its thing"), "{why}");
    assert!(stage.said.is_empty(), "the pointer stays where it is");
}

#[test]
fn grab_picks_up_carries_and_drops_by_clicks_alone() {
    let (mut stage, rtl, _) = Fake::of(&scene("carry"), "en");
    let take = play(&scene("carry"), &mut stage, rtl).expect("played");
    let way = take.clocks.marks["on-its-way"];
    let badge = |t| take.app(&Spot::Badge, t).map(|r| r.w);
    assert!(badge(way) > Some(3 * 27), "it says that it holds something");
    assert_eq!(
        badge(take.clocks.end_us),
        None,
        "Grab went off with the drop"
    );
    let desk = stage.dry.desk();
    let within = desk.things.iter().filter(|t| t.within.is_some());
    assert_eq!((within.count(), desk.holding()), (1, false));
}

#[test]
fn settings_shows_its_parts_only_once_its_key_was_clicked() {
    let settings = scene("settings");
    let (mut stage, rtl, rig) = Fake::of(&settings, "ar");
    let part = Spot::Part("settings.rail.mouse".into());
    assert_eq!(stage.find(&part), Ok(None));
    let take = play(&settings, &mut stage, rtl).expect("played");
    let window = rig.place.settings.as_ref().expect("a window").at;
    let end = take.look(take.clocks.end_us).expect("a look");
    assert_eq!(end.windows, [rig.place.keyboard, window]);
    let line = take.app(&part, take.clocks.marks["mouse"]).expect("a line");
    assert!(area::holds(window, line));
}

#[test]
fn a_wait_for_a_row_of_another_page_of_settings_ends_the_rehearsal() {
    let mut rows = scene("settings-rows");
    for id in ["settings.row.ui.hold_ring", "settings.row.mouse.hold_ms"] {
        let wait = Step::Until(Until::Shows(Spot::Part(id.into())));
        let sounds = Spot::Part("settings.rail.sounds".into());
        let at = rows.steps.iter().position(|s| match s {
            Step::Click(go) => go.to == sounds,
            _ => false,
        });
        rows.steps.truncate(at.expect("the click") + 1);
        rows.steps.push(wait);
        let (mut stage, rtl, _) = Fake::of(&rows, "en");
        let why = play(&rows, &mut stage, rtl).expect_err("it never comes");
        assert!(why.contains(id) && why.contains("would not come"), "{why}");
    }
}

#[test]
fn a_press_in_settings_does_what_a_click_there_does_once_it_is_let_go() {
    let (mut stage, ..) = Fake::of(&scene("settings"), "en");
    let part = |id: &str| Spot::Part(format!("settings.{id}"));
    let act = |stage: &mut Fake, on: Spot| {
        let at = stage.find(&on)?.ok_or("it does not show")?;
        stage.go(area::point(at, [0.5, 0.5]))?;
        stage.press()?;
        // It acts on what was pressed, wherever the pointer went.
        stage.go(Point { x: 5, y: 5 })?;
        stage.release()
    };
    let (folder, sign_in) = (part("row.kernel.settings_folder"), "row.kernel.sign_in");
    assert_eq!(act(&mut stage, Spot::Id("settings".into())), Ok(()));
    assert_eq!(stage.find(&folder), Ok(None), "on another page");
    assert_eq!(act(&mut stage, part("rail.system")), Ok(()));
    assert!(stage.find(&folder).is_ok_and(|r| r.is_some()));
    let why = act(&mut stage, part(sign_in)).expect_err("the start at sign-in");
    assert!(why.contains("kernel.sign_in would act outside"), "{why}");
}

#[test]
fn a_click_again_goes_out_so_many_times() {
    let rows = scene("settings-rows");
    let (mut stage, rtl, _) = Fake::of(&rows, "fr");
    play(&rows, &mut stage, rtl).expect("played");
    let again = stage.said.iter().filter(|s| *s == "again").count();
    assert_eq!(again, 14, "seven down and seven back");
}
