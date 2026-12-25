//! Tests of the rehearsal on a common screen: all of the shipped table holds, and a slip in it is told before a run.

use std::path::Path;

use kx_platform::ui::SysLook;
use kx_theme::Themes;

use super::*;
use crate::shots::ask::Ask;
use crate::shots::place::tests::SCREEN;
use crate::shots::plan::Pace;
use crate::shots::rig::note;
use crate::shots::table::{Crop, Scene, Shots, Spot, Step, Until, tests::shipped};

/// Rehearses all of `table`, its extra moments too.
fn held(table: &Shots) -> Result<(), String> {
    let themes = Themes::shipped().expect("themes");
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let set = Set {
        dir,
        table,
        themes: &themes,
        screen: SCREEN,
        pointer_px: SysLook::POINTER_PX,
        note: note(dir, table, SCREEN.all).expect("set").area(),
    };
    let ask = Ask {
        keep: Some("out".into()),
        ..Ask::default()
    };
    let pace = Pace {
        go: 1,
        click: 1,
        hold: 1,
    };
    all(set, &Plan::new(table, &ask, pace).expect("a plan"))
}

#[test]
fn every_picture_of_the_shipped_table_holds_what_the_page_needs() {
    assert_eq!(held(&shipped()), Ok(()));
}

/// Why the shipped table is refused with the crop of shot `name` changed by `slip`.
fn why(name: &str, slip: impl FnOnce(&mut [f64; 2], &mut [u32; 2])) -> String {
    let mut table = shipped();
    let mut shots = table.scene.iter_mut().flat_map(|s| &mut s.shot);
    let shot = shots.find(|s| s.name == name).expect("the shot");
    let Crop::Page(page) = &mut shot.crop else {
        panic!("a crop of its own size");
    };
    slip(&mut page.put, &mut page.size);
    held(&table).expect_err(name)
}

#[test]
fn a_crop_that_cannot_hold_what_the_list_promises_is_named_with_its_language_and_look() {
    // Arabic has its own place in this one, so only the others miss the edge.
    let got = why("mouse-menu-open", |put, _| put[0] = 59.0);
    assert!(got.starts_with("menu fr day: mouse-menu-open: "), "{got}");
    let got = why("mouse-carry", |put, _| put[0] = 118.0);
    assert!(
        got.contains("carry en day") && got.contains("the mark badge"),
        "{got}"
    );
    let got = why("mouse-files", |_, size| size[0] = 260);
    assert!(
        got.contains("files en day") && got.contains("second"),
        "{got}"
    );
}

#[test]
fn an_arrow_that_a_picture_cuts_is_refused_as_large_as_windows_draws_it() {
    let got = why("mouse-settings-key", |put, _| put[1] = 25.0);
    assert!(got.contains("settings-key en day"), "{got}");
    assert!(
        got.contains("the pointer at") && got.contains("does not stand whole"),
        "{got}"
    );
}

/// Why the shipped table is refused with the scene `name` changed by `slip`.
fn slipped(name: &str, slip: impl FnOnce(&mut Scene)) -> String {
    let mut table = shipped();
    let scene = table.scene.iter_mut().find(|s| s.name == name);
    slip(scene.expect("the scene"));
    held(&table).expect_err(name)
}

#[test]
fn what_would_hold_without_a_pixel_to_spare_is_refused_as_the_screen_may_be_one_off() {
    // Each of these was so in the first full run, where the first one failed.
    let got = slipped("ctrl-key", |s| {
        let Step::Key(turn) = &mut s.steps[0] else {
            panic!("a click on the key");
        };
        turn.at = [0.78, 0.22];
    });
    assert!(
        got.contains("ctrl-key en evening") && got.contains("does not stand whole"),
        "{got}"
    );
    let got = why("mouse-ring", |put, _| put[1] = 38.4);
    assert!(got.contains("the badge at"), "{got}");
    let got = slipped("settings", |s| {
        let Crop::Page(page) = &mut s.area else {
            panic!("a box of its own size");
        };
        (page.put[0], page.size[0]) = (0.0, 640);
    });
    assert!(got.contains("reaches past the scene's box"), "{got}");
}

#[test]
fn a_thin_pointer_over_the_marked_text_is_refused_as_windows_draws_it() {
    let got = slipped("text", |s| {
        for step in &mut s.steps {
            if let Step::Go(go) = step {
                (go.by, go.rtl) = ([0.0; 2], None);
            }
        }
    });
    assert!(got.contains("text en day"), "{got}");
    assert!(
        got.contains("the thin pointer at") && got.contains("covers the marked text"),
        "{got}"
    );
}

#[test]
fn a_picture_past_the_scenes_own_box_is_refused() {
    let got = slipped("carry", |s| {
        let Crop::Page(page) = &mut s.area else {
            panic!("a box of its own size");
        };
        page.size[1] = 80;
    });
    assert!(got.contains("reaches past the scene's box"), "{got}");
}

#[test]
fn a_step_that_would_wait_for_nothing_is_refused() {
    // Without its key, a click only chooses the file.
    let got = slipped("dropped", |s| {
        s.steps.remove(0);
    });
    assert!(
        got.contains("dropped en day") && got.contains("would not come"),
        "{got}"
    );
}

#[test]
fn a_scene_that_leaves_the_shortcuts_on_another_page_is_refused() {
    let next = |step: &Step| matches!(step, Step::Click(go) if go.to.ids() == ["layer-next"]);
    let got = slipped("shortcuts-pages", |s| {
        let last = s.steps.iter().rposition(next).expect("a click on Next");
        s.steps.truncate(last);
    });
    assert!(got.contains("shortcuts-pages en day"), "{got}");
    assert!(got.contains("another page than their first"), "{got}");
}

#[test]
fn a_key_that_the_shortcuts_cover_does_not_show() {
    let got = slipped("shortcuts-pages", |s| {
        let end = s.steps.len() - 1;
        let grab = Spot::Id("grab".into());
        s.steps.insert(end, Step::Until(Until::Shows(grab)));
    });
    assert!(got.contains("would not come"), "{got}");
}

#[test]
fn a_scene_that_leaves_the_pad_at_work_or_the_words_menu_open_is_refused() {
    let left = |name| {
        slipped(name, |s| {
            s.steps.pop().expect("the step that ends it");
        })
    };
    let got = left("scroll-pad-right");
    assert!(got.contains("it leaves the scroll pad at work"), "{got}");
    let got = left("words-menu");
    assert!(
        got.contains("it leaves the menu of the words open"),
        "{got}"
    );
}

#[test]
fn the_pad_frames_a_page_only_while_the_pointer_rests_on_it() {
    let got = slipped("scroll-page", |s| {
        s.steps.remove(1);
    });
    assert!(got.contains("Framed would not come"), "{got}");
}

#[test]
fn a_word_that_the_page_would_fade_is_refused_as_the_product_draws_it() {
    let got = why("words-row-forget", |_, size| size[0] = 320);
    assert!(
        got.contains("words-menu fr day: words-row-forget: a word at"),
        "{got}"
    );
}

#[test]
fn every_refusal_is_told_at_once() {
    let got = why("words-row-forget", |_, size| size[0] = 320);
    let lines: Vec<_> = got.lines().collect();
    assert!(
        lines.len() > 1 && lines.iter().all(|l| l.starts_with("words-menu ")),
        "{got}"
    );
}

/// Why the shipped scene `name` is refused, on its own, once `slip` changed it.
fn alone(name: &str, slip: impl FnOnce(&mut Scene)) -> String {
    let mut table = shipped();
    table.scene.retain(|s| s.name == name);
    slip(&mut table.scene[0]);
    held(&table).expect_err(name)
}

#[test]
fn a_seam_that_cuts_a_word_of_a_panel_is_refused() {
    // As the first pictures had it, with the seam where English has it.
    let got = alone("fill-list", |s| {
        for shot in &mut s.shot {
            if let Crop::Page(page) = &mut shot.crop {
                page.rtl = None;
                page.own.clear();
            }
        }
    });
    for of in ["fr day: fill-row", "ar evening: fill-row"] {
        let line = got.lines().find(|l| l.contains(of));
        let torn = line.is_some_and(|l| l.contains("two parts end"));
        assert!(torn, "{of}: {got}");
    }
}

#[test]
fn an_edge_within_a_word_of_the_banner_is_refused_where_the_banner_is_wide() {
    let got = alone("selected-ask", |s| {
        let shot = &mut s.shot[0];
        shot.scale = 4.0;
        if let Crop::Page(page) = &mut shot.crop {
            page.put[0] = 267.6;
        }
    });
    let wide = |of: &str| got.contains(&format!("{of}: selected-ask: a word at"));
    let others = ["en day", "ar day"].map(wide);
    assert!(wide("fr day") && others == [false; 2], "{got}");
}

#[test]
fn the_strip_by_a_caret_comes_only_after_a_click_there() {
    let got = alone("selected-paste", |s| {
        s.steps.remove(0);
    });
    assert!(got.contains("strip-paste") && got.contains("would not come"));
}

#[test]
fn the_strip_that_stays_under_the_banner_may_not_reach_into_a_picture() {
    let got = alone("selected-ask", |s| s.desk[0].at[1] = 0.1);
    assert!(got.contains("another window of the app reaches"), "{got}");
}
