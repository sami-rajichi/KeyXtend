//! Tests of what a picture is refused for before it is cut: each rule by a slip in the shipped table.

use super::*;

/// Why shot `name` of the scene `scene` in `lang` is refused after `slip` changed the scene.
fn why(name: &str, scene: &str, lang: &str, slip: impl FnOnce(&mut Scene)) -> String {
    let mut scene = super::scene(scene);
    slip(&mut scene);
    let set = Set::of(scene, lang, &Shows::default()).expect("a film that counts");
    let miss = set.with(|p| p.framed(set.shot(name)).err());
    let miss = miss.unwrap_or_else(|| panic!("{name} was not refused"));
    assert!(!miss.again, "another try gives the same: {}", miss.why);
    assert!(miss.why.starts_with(name), "{}", miss.why);
    miss.why
}

/// Has the first shot's crop lie `put` from its thing.
fn moved(scene: &mut Scene, put: [f64; 2]) {
    let crate::shots::table::Crop::Page(page) = &mut scene.shot[0].crop else {
        panic!("a crop of its own size");
    };
    page.put = put;
}

#[test]
fn a_pointer_that_is_not_asked_for_or_of_another_shape_is_refused() {
    let none = |s: &mut Scene| s.shot[0].pointer = Pointed::None;
    assert!(why("mouse-ring", "ring", "en", none).contains("the pointer None"));
    let arrow = |s: &mut Scene| s.shot[0].pointer = Pointed::Arrow;
    let got = why("mouse-text", "text", "en", arrow);
    assert!(got.contains("the thin one: true"), "{got}");
    let arrow = |s: &mut Scene| s.shot[0].pointer = Pointed::Arrow;
    let got = why("mouse-keyboard", "keyboard", "en", arrow);
    assert!(got.contains("one lies in it: false"), "{got}");
}

/// The scene `settings` with only its shot `name`, and `by` units further to the right on each way to a line of the list.
fn listed(s: &mut Scene, name: &str, by: f64) {
    use crate::shots::table::Step;
    s.shot.retain(|s| s.name == name);
    for step in &mut s.steps {
        if let Step::Click(go) = step
            && matches!(&go.to, Spot::Part(_))
        {
            go.by[0] += by;
        }
    }
}

#[test]
fn an_arrow_that_the_edge_cuts_or_the_page_fades_there_is_refused() {
    for name in ["mouse-settings-mouse", "mouse-settings-sounds"] {
        let got = why(name, "settings", "en", |s| listed(s, name, 11.0));
        assert!(got.contains("does not stand whole"), "{got}");
    }
}

#[test]
fn an_arrow_over_a_name_in_the_list_or_over_the_word_on_advanced_is_refused() {
    let system = "mouse-settings-system";
    // The longest name, which is drawn bold as the chosen one: plain, it would end before the arrow.
    let got = why(system, "settings", "fr", |s| listed(s, system, -5.0));
    assert!(got.contains("covers a word"), "{got}");
    let advanced = "mouse-settings-advanced";
    let got = why(advanced, "settings", "fr", |s| {
        listed(s, advanced, 0.0);
        let go = s.steps.iter_mut().rev().find_map(|step| match step {
            crate::shots::table::Step::Go(go) => Some(go),
            _ => None,
        });
        go.expect("the way to it").by[0] = -18.0;
    });
    assert!(got.contains("covers a word"), "{got}");
}

#[test]
fn a_title_of_settings_that_the_edge_cuts_is_refused() {
    let name = "mouse-settings-advanced";
    let own = |s: &mut Scene| {
        listed(s, name, 0.0);
        let crate::shots::table::Crop::Page(page) = &mut s.shot[0].crop else {
            panic!("a crop of its own size");
        };
        page.rtl = None;
    };
    let got = why(name, "settings", "ar", own);
    assert!(got.contains("a word at") && got.contains("fades"), "{got}");
}

#[test]
fn another_window_of_the_app_in_it_is_refused() {
    let mut set = set("rclick-key", "en");
    let shot = set.shot("mouse-rclick-key").clone();
    let framed = |set: &Set| set.with(|p| p.framed(&shot).map(|f| f.cut.from));
    let cut = framed(&set).expect("alone");
    let last = set.take.looks.last_mut().expect("a look");
    last.windows
        .push(area::rect(cut.x - 90, cut.y - 90, 100, 100));
    let miss = framed(&set).expect_err("a tip");
    assert!(
        !miss.again && miss.why.contains("another window of the app"),
        "{miss:?}"
    );
    let last = set.take.looks.last_mut().expect("a look");
    last.windows[1] = area::grown(cut, 9);
    let miss = framed(&set).expect_err("a panel");
    assert!(
        miss.why.contains("another window"),
        "over all of the key: {miss:?}"
    );
    let last = set.take.looks.last_mut().expect("a look");
    last.windows[1] = area::rect(cut.x - 100, cut.y - 90, 100, 100);
    assert!(framed(&set).is_ok(), "one beside it does not matter");
}

#[test]
fn the_window_of_a_key_that_reaches_a_little_past_its_edge_is_no_other_one() {
    // The round corner's box ended two pixels past the keyboard's in the first real run.
    let mut set = set("rclick-key", "en");
    let shot = set.shot("mouse-rclick-key").clone();
    let last = set.take.looks.last_mut().expect("a look");
    let key = last.parts[&Spot::Id("rclick".into())].at;
    last.windows[0].w = key.x + key.w - 2 - last.windows[0].x;
    let framed = set.with(|p| p.framed(&shot).map(|_| ()));
    assert!(framed.is_ok(), "{framed:?}");
}

#[test]
fn what_one_must_read_may_not_lie_where_the_page_fades_the_edges() {
    let got = why("mouse-text", "text", "en", |s| moved(s, [4.0, 27.0]));
    assert!(got.contains("a word at") && got.contains("fades"), "{got}");
    let got = why("mouse-ring", "ring", "en", |s| moved(s, [73.6, 39.2]));
    assert!(got.contains("the badge at"), "{got}");
    let set = set("rclick-key", "en");
    let wide = set.with(|p| {
        let p = Played { fade: 20.0, ..*p };
        p.framed(set.shot("mouse-rclick-key")).err()
    });
    let why_not = wide.expect("a key at the edge").why;
    assert!(
        why_not.contains("grab at") || why_not.contains("rclick at"),
        "{why_not}"
    );
    let next = "mouse-settings-next";
    let got = why(next, "settings", "fr", |s| {
        s.shot.retain(|s| s.name == next);
        moved(s, [106.0, 3.0]);
    });
    assert!(got.contains("next at"), "{got}");
}

#[test]
fn a_name_under_the_menu_and_a_word_under_the_badge_or_the_burst_are_refused() {
    let named = |s: &mut Scene| s.desk[0].bare = false;
    let got = why("mouse-menu-open", "menu", "en", named);
    assert!(got.contains("the menu covers the name"), "{got}");
    // The menu's words begin at its corner, so the badge, the burst and the pointer lie on them.
    let set = set("menu", "fr");
    let mut desks = set.stage.dry.desks.clone();
    for (_, desk) in &mut desks {
        desk.rows.lead = 10;
    }
    let miss = set.with(|p| {
        let p = Played {
            desks: &desks,
            ..*p
        };
        p.framed(set.shot("mouse-menu-open")).err()
    });
    let miss = miss.expect("a covered word");
    assert!(
        !miss.again && miss.why.contains("covers a word"),
        "{miss:?}"
    );
}

#[test]
fn a_picture_for_every_language_holds_no_word_of_one() {
    let at_end = |s: &mut Scene| s.shot[0].moment = Moment::End;
    let got = why("mouse-ring", "ring", "en", |s| {
        at_end(s);
        s.shot[0].marks.clear();
    });
    assert!(
        got.contains("every language, and the menu's words"),
        "{got}"
    );
    let got = why("mouse-ring", "ring", "en", |s| s.desk[0].bare = false);
    assert!(got.contains("every language, and a name"), "{got}");
    let got = why("mouse-carry", "carry", "en", |s| s.shot[0].once = true);
    assert!(
        got.contains("every language, and the badge's word"),
        "{got}"
    );
}
