//! The About page (P14): its version's card, its rows with and without the new-version ones, and its keys, each of
//! which opens exactly its own page or folder on a thread of its own and writes nothing.

use super::{SetRig, en, id, real, sane};
use crate::about::{MAKER, RELEASED, UNRELEASED, about};
use crate::words;
use kx_module_api::HostOs;
use kx_module_api::page::Action;
use kx_module_api::ports::{Feature, FeatureState, LinkError, Looking};
use kx_ui::i18n::keys::SET_APPLIES;
use kx_ui::settings_acts as acts;
use serde_json::Value as Json;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The longest a test waits for a page's own thread.
pub const WAIT: Duration = Duration::from_secs(10);
/// The page's rows under its card, where the copy looks for new versions, and each button row's act.
pub const ROWS: [&str; 6] = ["look", "maker", "website", "problems", "licence", "parts"];
const KEYS: [(&str, Action); 3] = [
    ("maker", Action::MakerPage),
    ("website", Action::Website),
    ("problems", Action::ProblemPage),
];

/// What a test hears of a copy's web pages, and the refusals it has them give.
pub struct Opened {
    /// Each page asked for, in order.
    pub asked: Receiver<Action>,
    /// The refusals still to give, the next one last.
    pub refusals: Arc<Mutex<Vec<LinkError>>>,
}

/// The window of a released copy, and what its pages hear.
pub fn copy() -> (SetRig, Opened) {
    let r = SetRig::new();
    let (tell, asked) = channel();
    let refusals: Arc<Mutex<Vec<LinkError>>> = Arc::default();
    let refuse = Arc::clone(&refusals);
    r.rig
        .hub
        .set_about(about(RELEASED, PathBuf::new(), move |page| {
            // A test that hears nothing dropped the other end.
            let _ = tell.send(page);
            refuse.lock().unwrap().pop().map_or(Ok(()), Err)
        }));
    (r, Opened { asked, refusals })
}

/// The window of a released copy on its About page, and what its pages hear.
pub fn shown() -> (SetRig, Opened) {
    let (r, opened) = copy();
    open(&r);
    (r, opened)
}

/// The window of a development build, which has no new-version rows and no licences folder, on its About page.
fn unreleased() -> SetRig {
    let mut owners = real();
    owners.retain(|o| o.owner != id("news"));
    for o in &mut owners {
        if let Some(page) = o.page.as_mut().filter(|_| o.owner == id("kernel")) {
            Arc::make_mut(page).rows.retain(|r| r.key != "parts");
        }
    }
    let rule = sane(&owners);
    let r = SetRig::over(owners, rule);
    r.rig
        .hub
        .set_about(about(UNRELEASED, PathBuf::new(), |_| Ok(())));
    open(&r);
    r
}

/// Opens the page by its row.
pub fn open(r: &SetRig) {
    let row = r.find("about");
    assert_eq!(
        (&row["kind"], &row["owner"]),
        (&"page".into(), &"kernel".into())
    );
    assert!(r.act(acts::OPEN, "kernel", "about", 0));
}

/// The row keys of each page from the one shown, which turn to the last.
fn pages(r: &SetRig) -> Vec<Vec<String>> {
    let keys = |v: Json| {
        let rows = v["rows"].as_array().unwrap().clone();
        let key = |r: &Json| r["key"].as_str().unwrap().to_owned();
        rows.iter().map(key).collect()
    };
    let mut out = vec![keys(r.view())];
    while r.act(acts::PAGE, "", "", 1) {
        out.push(keys(r.view()));
    }
    out
}

#[test]
fn the_row_that_opens_it_is_the_last_of_features_and_systems_one_page() {
    let r = SetRig::new();
    r.go("system");
    let view = r.view();
    let keys: Vec<&Json> = view["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["key"])
        .collect();
    assert_eq!(
        keys,
        ["sign_in", "features", "settings_folder", "quit", "about"]
    );
    assert_eq!((&view["pages"], &view["about"]), (&1.into(), &Json::Null));
}

#[test]
fn a_released_copy_shows_its_version_then_five_to_a_page() {
    let (r, _opened) = shown();
    let view = r.view();
    assert_eq!(view["sub"]["id"], "about");
    assert_eq!(view["sub"]["name"], "About KeyXtend");
    let card = &view["about"];
    assert_eq!(
        (&card["name"], &card["said"]),
        (&"KeyXtend".into(), &"Version 1.0.0".into())
    );
    assert_eq!(card["look"]["key"], "look_now");
    assert_eq!(card["look"]["owner"], "news");
    assert_eq!(
        pages(&r),
        [&ROWS[..4], &ROWS[4..]],
        "the card is the first of five"
    );
    assert_eq!(r.view()["about"], Json::Null, "the second page has no card");
    assert!(r.act(acts::PAGE, "", "", -1));
    assert!(!r.view()["about"].is_null());
}

#[test]
fn a_development_build_says_so_and_fits_one_page() {
    let r = unreleased();
    let card = &r.view()["about"];
    assert_eq!(card["said"], "Development build 0.0.0");
    assert_eq!(card["look"], Json::Null);
    assert_eq!(pages(&r), [&ROWS[1..5]]);
}

#[test]
fn a_short_window_pages_the_card_with_the_rows() {
    let (mut r, _opened) = shown();
    r.per(3);
    assert_eq!(pages(&r), [&ROWS[..2], &ROWS[2..5], &ROWS[5..]]);
    r.per(1);
    assert!(r.act(acts::BACK, "", "", 0));
    open(&r);
    assert!(
        r.view()["rows"].as_array().unwrap().is_empty(),
        "the card alone"
    );
    assert_eq!(pages(&r).len(), 1 + ROWS.len());
}

/// The name and hint of each row that opens a page.
fn told(r: &SetRig) -> [(String, String); 3] {
    ["maker", "website", "problems"].map(|key| {
        let row = r.row(key);
        ["label", "hint"]
            .map(|said| row[said].as_str().unwrap().to_owned())
            .into()
    })
}

#[test]
fn the_rows_name_the_maker_and_the_addresses_in_the_windows_language() {
    let (mut r, _opened) = shown();
    let (maker, site) = ("github.com/sami-rajichi", "sami-rajichi.github.io/KeyXtend");
    let en = told(&r);
    assert_eq!(en[0], (format!("Made by {MAKER}"), maker.to_owned()));
    let bare = "no scheme, no last slash";
    assert_eq!(en[1], ("Website".to_owned(), site.to_owned()), "{bare}");
    assert_eq!(en[2].0, "Report a problem");
    r.lang("ar");
    let ar = told(&r);
    assert_eq!(ar[0], (format!("من تطوير {MAKER}"), maker.to_owned()));
    assert_eq!(ar[1].1, site);
    assert_eq!(r.view()["about"]["said"], "الإصدار 1.0.0");
}

#[test]
fn each_row_has_an_icon_and_the_licence_only_says_its_sentence() {
    let (r, _opened) = shown();
    for key in ROWS {
        let icon = r.find(key)["icon"].clone();
        assert!(icon.as_str().is_some_and(|i| !i.is_empty()), "{key}");
    }
    let licence = r.find("licence");
    assert_eq!(licence["kind"], "text");
    let sentence =
        "Free to use, and to share unchanged. Selling it or copying its code is not allowed.";
    assert_eq!(licence["hint"], sentence);
    let quit = r.find("quit");
    assert_eq!(quit.get("icon"), None, "a section's rows have none");
}

#[test]
fn each_key_opens_exactly_its_page_and_writes_nothing() {
    let (r, opened) = shown();
    for (key, page) in KEYS {
        let row = r.row(key);
        assert_eq!(row["action"], serde_json::to_value(page).unwrap());
        assert!(press(&r, key), "{key}");
        assert_eq!(opened.asked.recv_timeout(WAIT), Ok(page), "{key}");
    }
    assert!(opened.asked.try_recv().is_err(), "once each");
    assert!(r.sent().is_empty(), "no write and nothing asked of the app");
}

/// Presses row `key`, again while the page before it is still on its way.
pub fn press(r: &SetRig, key: &str) -> bool {
    let until = std::time::Instant::now() + WAIT;
    while !r.act(acts::PRESS, "kernel", key, 0) {
        if std::time::Instant::now() > until {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

#[test]
fn a_hub_that_was_told_nothing_opens_nothing() {
    let r = SetRig::on(HostOs::Linux);
    open(&r);
    assert_eq!(r.view()["about"], Json::Null);
    for key in ["maker", "website", "problems", "parts"] {
        r.find(key);
        assert!(!r.act(acts::PRESS, "kernel", key, 0), "{key}");
    }
}

#[test]
fn the_footer_says_that_pages_open_in_the_browser_where_a_row_opens_one() {
    let (mut r, _opened) = shown();
    let view = r.view();
    assert_eq!(view["note"], "Pages open in your browser.");
    assert_eq!(view["noteIcon"], "arrow-up-right");
    assert!(r.act(acts::PAGE, "", "", 1));
    assert_eq!(
        r.view()["note"],
        "",
        "nothing there opens a page or changes a setting"
    );
    r.per(2);
    assert!(r.act(acts::BACK, "", "", 0));
    open(&r);
    let applies = en().text(SET_APPLIES);
    assert_eq!(r.view()["note"], applies, "the switch alone under the card");
}

#[test]
fn the_card_says_that_a_look_runs_and_why_it_cannot() {
    let (r, _opened) = shown();
    let (bus, _sent, _ears) = words::heard(&r.rig);
    bus.publish(&Looking { on: true }).unwrap();
    assert_eq!(r.view()["about"]["said"], "Version 1.0.0 · Looking…");
    bus.publish(&Looking { on: false }).unwrap();
    let (id, state) = (id("news"), FeatureState::Off);
    r.desk.post(vec![Feature { id, state }]);
    let said = r.view()["about"]["said"].clone();
    assert!(
        said.as_str()
            .unwrap()
            .starts_with("Version 1.0.0 · Waits for"),
        "{said}"
    );
}
