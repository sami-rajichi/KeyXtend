//! The About page over the whole app (P14): it tells the version this copy was built with, each of its keys opens
//! exactly its page in the browser or the licences' folder, and a development build, which looks for no new version,
//! still has a whole page.

use crate::rig::{Rig, WAIT};
use keyxtend::about::VERSION;
use keyxtend::boot::Boot;
use keyxtend::hidden::Run;
use keyxtend::news;
use kx_module_api::HostOs;
use kx_module_api::ports::{AppVersion, FolderPath};
use kx_platform::LICENCES_DIR;
use kx_platform::ships::Ships;
use kx_ui::settings_acts::{OPEN, PAGE, PRESS, SECTION};
use serde_json::Value as Json;
use std::time::Instant;

/// The page's owner, its section and the row that opens it.
const OWNER: &str = "kernel";
const SYSTEM: &str = "system";
const ABOUT: &str = "about";
/// Each key of the page that opens a web page, and the page.
const PAGES: [(&str, &str); 3] = [
    ("maker", "https://github.com/sami-rajichi"),
    ("website", "https://sami-rajichi.github.io/KeyXtend/"),
    (
        "problems",
        "https://github.com/sami-rajichi/KeyXtend/issues",
    ),
];

/// The app of `rig` as a copy of version `mine`, started, its Settings on the About page.
fn shown(rig: &Rig, mine: &str) -> Boot {
    let ships = news::offered(Ships::every(), AppVersion::parse(mine));
    let run = Run::Normal;
    let mut boot = rig.load_of(&run, rig.services(&run), HostOs::Windows, &ships);
    boot.start().unwrap();
    boot.hub.settings_open();
    assert!(boot.hub.settings_act(SECTION, "", SYSTEM, 0));
    assert!(boot.hub.settings_act(OPEN, OWNER, ABOUT, 0));
    boot
}

/// The view of `boot`'s Settings window now.
fn view(boot: &Boot) -> Json {
    serde_json::from_str(&boot.hub.settings_view()).unwrap()
}

/// The row keys of each page of the About page, from the first.
fn pages(boot: &Boot) -> Vec<Vec<String>> {
    let keys = |v: &Json| {
        let rows = v["rows"].as_array().unwrap().iter();
        rows.map(|r| r["key"].as_str().unwrap().to_owned())
            .collect()
    };
    let mut out = vec![keys(&view(boot))];
    while boot.hub.settings_act(PAGE, "", "", 1) {
        out.push(keys(&view(boot)));
    }
    out
}

/// Presses row `key`, again while the page before it is still on its way; false when none opened within `WAIT`.
fn press(boot: &Boot, key: &str) -> bool {
    let until = Instant::now() + WAIT;
    while !boot.hub.settings_act(PRESS, OWNER, key, 0) {
        if Instant::now() > until {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

#[test]
fn it_tells_the_version_and_each_key_opens_exactly_its_page() {
    let rig = Rig::new();
    let boot = shown(&rig, "1.0.0");
    let said = view(&boot)["about"]["said"].clone();
    assert!(said.as_str().unwrap().contains(VERSION), "{said}");
    for (n, (key, page)) in (1..).zip(PAGES) {
        assert!(press(&boot, key), "{key}");
        assert!(rig.web.wait_left(n, WAIT), "{key}");
        let last = rig.web.opened().pop().unwrap();
        assert_eq!(last.expose(), page, "{key}");
    }
    assert_eq!(rig.web.opened().len(), PAGES.len());
    assert!(!rig.files().settings.exists(), "nothing is saved");
}

#[test]
fn a_development_build_has_the_page_without_the_look() {
    let rig = Rig::new();
    let boot = shown(&rig, "0.0.0");
    assert!(view(&boot)["about"]["look"].is_null());
    let keys = ["maker", "website", "problems", "licence"];
    assert_eq!(pages(&boot), [keys]);
}

#[test]
fn the_licences_folder_beside_the_program_has_its_key() {
    let rig = Rig::new();
    let folder = rig.exe.path().join(LICENCES_DIR);
    std::fs::create_dir(&folder).unwrap();
    let boot = shown(&rig, "1.0.0");
    let want: [&[&str]; 2] = [
        &["look", "maker", "website", "problems"],
        &["licence", "parts"],
    ];
    assert_eq!(pages(&boot), want);
    assert!(boot.hub.settings_act(PRESS, OWNER, "parts", 0));
    assert!(rig.folders.wait_shown(1, WAIT));
    assert_eq!(rig.folders.shown(), [FolderPath::new(folder).unwrap()]);
}
