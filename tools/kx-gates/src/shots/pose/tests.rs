//! What a scene tells the test build, and how it is written.

use kx_test_support::golden::assert_golden;
use kx_test_support::tempdir::TempDir;

use super::*;
use crate::shots::area;
use crate::shots::desk::tests::desk;
use crate::shots::place::tests::SCREEN;
use crate::shots::table::{Kind, Shots, tests::shipped};

#[test]
fn a_scenes_pose_takes_its_words_from_the_language_and_its_page_from_the_desk() {
    let on = desk("fr", &[(Kind::Page, "heading", [0.5, 0.5])]);
    let french = &shipped().lang[1];
    let pose = |before: Option<&str>, page| Pose {
        before: before.map(str::to_string),
        page,
        ..Pose::default()
    };
    let made = &shipped().made;
    let told = |p: &Pose| Told::of(p, french, (&on, SCREEN), made);
    assert_eq!(told(&Pose::default()), Ok(Told::default()));
    let typed = told(&pose(Some("begun"), Some(Paged::Unseen))).expect("a pose");
    assert_eq!((&*typed.before, typed.page), ("la mai", Page::Unseen));
    let page = |name: &str| pose(None, Some(Paged::Thing(name.into())));
    let at = on.sheet_of(&Spot::Thing("heading".into())).expect("it");
    assert_eq!(told(&page("heading")).map(|t| t.page), Ok(Page::At(at)));
    assert!(told(&page("none")).is_err() && told(&pose(Some("none"), None)).is_err());
}

#[test]
fn what_a_scene_tells_on_the_way_keeps_the_rest_and_lasts_for_one_pose() {
    let table = shipped();
    let begun = Told {
        before: "la".into(),
        ..Told::default()
    };
    let typed = |into| Say::Typed {
        into,
        word: "find".into(),
    };
    let with = with(&table, None);
    let then = |told: &Told, say: &Say| told.then(say, &with);
    let boxed = then(&begun, &typed(Line::Box)).expect("typed");
    assert_eq!(
        (&*boxed.before, &boxed.typed),
        ("lafri", &Some((Line::Box, vec!["fri".into()])))
    );
    let copied = then(&boxed, &Say::Copied).expect("copied");
    assert!(copied.copied && copied.typed.is_none() && copied.before == "lafri");
    let clip = then(&begun, &typed(Line::Clip)).expect("typed");
    assert_eq!(clip.before, "la");
    let none = Say::Typed {
        into: Line::Clip,
        word: "none".into(),
    };
    assert!(then(&begun, &none).is_err());
    let menu = then(&copied, &Say::Menu([0.5, 0.2])).expect("a menu");
    let at = Point { x: 500, y: 200 };
    assert_eq!(
        (menu.menu.clone(), menu.copied),
        (Some((at, "en".into())), false)
    );
    let told = then(&menu, &Say::Note(Note::News)).expect("a notice");
    assert_eq!((told.note, &told.menu), (Some(Note::News), &None));
    let gone = then(&told, &Say::Away).expect("nothing more");
    assert_eq!((gone.note, &*gone.before), (None, "lafri"));
}

#[test]
fn a_page_of_dictation_comes_with_what_its_language_says_and_goes_with_the_next_pose() {
    let table = shipped();
    let with = with(&table, None);
    let home = Say::Voice("home".into());
    let page = Told::default().then(&home, &with);
    let page = page.expect("a page");
    let own = |v: &(String, String, Dictated)| (v.0.clone(), v.1.clone(), v.2.name.clone());
    let want = ["home", "en", "English"].map(String::from);
    assert_eq!(page.voice.as_ref().map(own), Some(want.into()));
    let gone = page.then(&Say::Away, &with);
    assert!(gone.is_ok_and(|told| told.voice.is_none()));
    let said = &BTreeMap::new();
    let none = Told::default().then(&home, &With { said, ..with });
    assert!(none.is_err(), "nothing is said");
}

#[test]
fn a_page_of_snip_comes_over_the_scenes_ground_and_goes_with_the_next_pose() {
    let table = shipped();
    let (with, bare) = (with(&table, Some(under())), with(&table, None));
    let strip = Say::Snip("strip".into());
    let page = Told::default().then(&strip, &with).expect("a page");
    assert_eq!(page.snip, Some(("strip".into(), under())));
    let gone = page.then(&Say::Away, &with);
    assert!(gone.is_ok_and(|told| told.snip.is_none()));
    let none = Told::default().then(&strip, &bare);
    assert!(none.is_err(), "the scene takes no part");
}

#[test]
fn the_first_login_of_the_lists_fills_the_form_line_by_line() {
    let table = shipped();
    let with = with(&table, None);
    let none = Told::default().then(&Say::Login, &with);
    assert!(none.is_err(), "it has no lists");
    let listed = Told {
        lists: (lists(), false),
        ..Told::default()
    };
    let login = listed.then(&Say::Login, &with).expect("a login");
    let all = ["Shop", "anna@example.com", "none"].map(String::from);
    assert_eq!(login.typed, Some((Line::Fill, all.to_vec())));
}

/// Made-up lists.
fn lists() -> Lists {
    Lists {
        copies: vec!["Milk".into(), String::new()],
        pinned: 1,
        logins: vec![["Shop", "anna@example.com", "none"].map(String::from)],
        people: vec![["Home", "anna@example.com"].map(String::from)],
        places: [["stick", "BACKUP (E:)"], ["folder", "Papers"]]
            .iter()
            .map(|p| p.map(String::from))
            .collect(),
    }
}

/// A telling in the first language of `table`, with what lies `under` Snip.
fn with(table: &Shots, under: Option<Under>) -> With<'_> {
    With {
        lang: &table.lang[0],
        room: area::rect(0, 100, 1000, 500),
        said: &table.said,
        under,
    }
}

/// Made-up ground under Snip.
fn under() -> Under {
    Under {
        screen: area::rect(100, 50, 400, 200),
        dpi: 144,
        part: area::rect(120, 60, 200, 80),
        editor: Some(area::rect(90, 40, 300, 180)),
        cover: Some(area::rect(150, 80, 60, 20)),
    }
}

/// Made-up texts for Dictation.
fn said() -> Dictated {
    let [name, said, later, card, folder] =
        ["English", "One.", "Two.", "A card", "D:/models"].map(String::from);
    Dictated {
        name,
        said,
        later,
        card,
        folder,
    }
}

#[test]
fn a_pose_is_written_as_the_test_builds_own_test_reads_it() {
    let screen = area::rect(0, 0, 1920, 1032);
    let told = Told {
        secret: true,
        before: "« le \"jar".into(),
        page: Page::At(area::rect(10, 20, 300, 200)),
        emails: vec!["lina@example.com".into(), "club@example.org".into()],
        version: Some("1.0.0".into()),
        past: Some([5, 60]),
        lists: (lists(), true),
        strip: Some((Found::Marked(area::rect(30, 40, 90, 20)), screen, 120)),
        copied: true,
        typed: Some((Line::Clip, vec!["jar".into()])),
        note: Some(Note::Stopped),
        menu: Some((Point { x: 40, y: 50 }, "ar".into())),
        voice: Some(("home".into(), "en".into(), said())),
        snip: Some(("strip".into(), under())),
    };
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/pose.toml");
    assert_golden(file, &told.text(7));
    let caret = Told {
        strip: Some((Found::Caret(area::rect(30, 40, 2, 20)), screen, 120)),
        ..Told::default()
    };
    let text = caret.text(1);
    assert!(text.contains("caret = [30, 40, 2, 20]"), "{text}");
    assert!(
        !text.contains("copied") && !text.contains("copies"),
        "{text}"
    );
    let page = |page| Told {
        page,
        ..Told::default()
    };
    assert!(page(Page::Unseen).text(1).contains("page = []"));
    assert!(!page(Page::None).text(1).contains("page"));
}

#[test]
fn each_pose_has_a_number_of_its_own_which_the_log_repeats() {
    let dir = TempDir::new("poser").expect("a folder");
    let poser = Poser::new(dir.path(), "pose.toml");
    let tell = || poser.tell(&Told::default()).expect("written");
    assert_eq!((tell(), tell()), (1, 2));
    let text = std::fs::read_to_string(&poser.file).expect("reads");
    assert!(text.contains("number = 2"), "{text}");
    assert!(!poser.file.with_extension(PART).exists());
    let log = "12:00 WARN posed: 12\n12:01 WARN another: 1\n";
    assert!(taken(log, "posed: ", 12) && !taken(log, "posed: ", 1));
    let none = Poser::new(&dir.path().join("none"), "pose.toml");
    let why = none.tell(&Told::default()).expect_err("no folder");
    assert!(!why.contains("poser"), "{why}");
}
