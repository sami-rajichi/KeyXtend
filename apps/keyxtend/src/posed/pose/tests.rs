//! Tests of the poses: what the picture tool writes is what the app reads, and only a new number is taken.

use super::*;
use crate::posed::beside::Note;
use kx_module_api::ports::{PlaceKind, Point};
use kx_test_support::tempdir::TempDir;
use std::path::Path;

/// A pose as the picture tool writes it, by that tool's own test.
const WRITTEN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/kx-gates/fixtures/pose.toml"
));

/// Writes `text` as the file of poses in `dir`: its path.
pub fn told(dir: &Path, text: &str) -> PathBuf {
    let file = dir.join("pose.toml");
    fs::write(&file, text).expect("written");
    file
}

/// Each of `all` as a text of its own.
fn sets(all: &[&str]) -> Vec<String> {
    all.iter().map(|t| (*t).to_owned()).collect()
}

/// The lists that it holds.
fn made() -> Made {
    Made {
        copies: sets(&["Milk", ""]),
        pinned: 1,
        logins: vec![["Shop", "anna@example.com", "none"].map(String::from)],
        people: vec![["Home", "anna@example.com"].map(String::from)],
        places: vec![
            (PlaceKind::Removable, "BACKUP (E:)".into()),
            (PlaceKind::Folder, "Papers".into()),
        ],
        backed: true,
    }
}

/// The page that it shows.
#[cfg(feature = "mod-voice")]
fn voice() -> Voice {
    use crate::posed::voice::Words;
    let [iso, name, said, later, card, folder] =
        ["en", "English", "One.", "Two.", "A card", "D:/models"].map(String::from);
    Voice {
        shows: "home".into(),
        words: Words {
            iso,
            name,
            said,
            later,
            card,
            folder,
        },
    }
}

/// The page of Snip that it shows, and what lies under it.
#[cfg(feature = "mod-snip")]
fn snip() -> Snip {
    let rect = |x, y, w, h| Rect { x, y, w, h };
    Snip {
        shows: "strip".into(),
        picture: "ground.raw".into(),
        screen: rect(100, 50, 400, 200),
        dpi: 144,
        part: rect(120, 60, 200, 80),
        editor: Some(rect(90, 40, 300, 180)),
        cover: Some(rect(150, 80, 60, 20)),
    }
}

#[test]
fn a_pose_reads_as_the_picture_tool_writes_it() {
    let rect = |x, y, w, h| Rect { x, y, w, h };
    let marked = Marked {
        text: Some(rect(30, 40, 90, 20)),
        caret: None,
        screen: Some((rect(0, 0, 1920, 1032), 120)),
        copied: true,
    };
    let beside = Beside {
        note: Some(Note::Stopped),
        menu: Some(Point { x: 40, y: 50 }),
        speaks: Some("ar".into()),
    };
    let want = Pose {
        number: 7,
        boxed: 7,
        secret: true,
        before: "« le \"jar".into(),
        page: Page::At(rect(10, 20, 300, 200)),
        emails: sets(&["lina@example.com", "club@example.org"]),
        version: Some("1.0.0".into()),
        past: [5, 60],
        marked,
        made: made(),
        beside,
        typed: Some((Line::Clip, vec!["jar".into()])),
        #[cfg(feature = "mod-voice")]
        voice: Some(voice()),
        #[cfg(feature = "mod-snip")]
        snip: Some(snip()),
    };
    assert_eq!(Pose::parse(WRITTEN), Some(want));
    let caret = Pose::parse("caret = [30, 40, 2, 20]").map(|p| p.marked.caret);
    assert_eq!(caret, Some(Some(rect(30, 40, 2, 20))));
    assert_eq!(Pose::parse(""), Some(Pose::default()));
    let unseen = Pose::parse("page = []").map(|p| p.page);
    assert_eq!(unseen, Some(Page::Unseen));
}

#[test]
fn anything_else_is_no_pose() {
    for bad in [
        "number = -1",
        "number = \"1\"",
        "page = [1, 2, 3]",
        "page = [1, 2, 3, 4.5]",
        "emails = [1]",
        "typed = [\"desk\", \"a\"]",
        "note = \"other\"",
        "menu = [1]",
        "version = 1",
        "past = [1]",
        "marked = [1, 2, 3]",
        "logins = [[\"a\", \"b\"]]",
        "places = [[\"cloud\", \"a\"]]",
        "more = true",
        "snip = 1",
        "[snip]\npart = [1, 2, 3, 4]",
        "[snip]\nshows = \"strip\"\npart = [1]",
        "[snip]\nshows = \"strip\"\nmore = 1",
        "before =",
    ] {
        assert_eq!(Pose::parse(bad), None, "{bad:?}");
    }
}

#[test]
fn only_a_pose_of_another_number_is_taken_and_heard_once() {
    let dir = TempDir::new("poses").expect("a folder");
    let file = told(dir.path(), "number = 1");
    let poses = Poses::open(file);
    assert_eq!(poses.now().number, 1, "the first is read at once");
    let heard = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&heard);
    poses.hear(Box::new(move |p| held(&into).push(p.before.clone())));
    for text in [
        "number = 1\nbefore = \"no\"",
        "number = 2\nbefore = \"yes\"",
        "number = 2\nbefore = \"no\"",
        "number =",
        "number = 3\nbefore = \"again\"",
    ] {
        told(dir.path(), text);
        poses.look();
    }
    assert_eq!(*held(&heard), ["yes", "again"]);
    assert_eq!(poses.now().number, 3);
}

#[test]
fn without_a_file_there_is_an_empty_text_box() {
    let poses = Poses::open(PathBuf::from("none"));
    assert_eq!(poses.now(), Pose::default());
}
