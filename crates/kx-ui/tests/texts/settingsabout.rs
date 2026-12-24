//! The About page's cases in the Settings fixture: a development build's one page, the first page of a released copy
//! whose problems page did not open, and its last page once the licences' folder did not, which the fit test draws at
//! every size.

use crate::about::{RELEASED, UNRELEASED, about};
use crate::settingsview::{Desk, desk, view};
use kx_module_api::Mono;
use kx_module_api::page::{Action, Section};
use kx_module_api::ports::{LinkError, SettingsDesk};
use kx_platform::{APP_DIR_NAME, LICENCES_DIR};
use kx_platform_fake::FakeClock;
use kx_ui::Hub;
use kx_ui::i18n::spelled;
use kx_ui::settings_acts as acts;
use serde_json::Value;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The longest the case waits for the page's own thread.
const WAIT: Duration = Duration::from_secs(10);
/// The row whose page does not open, and the system's answer.
const MISSED: &str = "problems";
const REFUSED: i32 = 5;
/// The row of the licences' folder, which opens in no fixture.
const PARTS: &str = "parts";
/// The separator the fixture spells a folder with on every system, so it is one file.
const SEPARATOR: &str = "\\";

/// The hub of a copy of `version` in language `tag` with the Settings window open over `desk`, its pages opening by
/// `open`.
pub fn of_version(
    version: &str,
    tag: &str,
    desk: Arc<dyn SettingsDesk>,
    open: impl Fn(Action) -> Result<(), LinkError> + Send + Sync + 'static,
) -> Arc<Hub> {
    in_folder(version, tag, desk, open, PathBuf::new())
}

/// The same with the licences in `licences`.
fn in_folder(
    version: &str,
    tag: &str,
    desk: Arc<dyn SettingsDesk>,
    open: impl Fn(Action) -> Result<(), LinkError> + Send + Sync + 'static,
    licences: PathBuf,
) -> Arc<Hub> {
    let (hub, _host) = crate::qml::hub(tag);
    hub.set_about(about(version, licences, open));
    hub.settings_attach(desk, Arc::new(FakeClock::new(Mono::from_us(0))));
    hub.settings_open();
    hub
}

/// The desk of a development build, which neither looks for new versions nor holds a licences folder.
fn unreleased() -> Arc<Desk> {
    let Desk { mut owners, rule } = Arc::into_inner(desk(None)).expect("one hand holds it");
    owners.retain(|o| o.owner.as_str() != "news");
    for page in owners.iter_mut().filter_map(|o| o.page.as_mut()) {
        Arc::make_mut(page).rows.retain(|r| r.key != "parts");
    }
    Arc::new(Desk { owners, rule })
}

/// The About page of `hub`, each page of it.
pub fn about_pages(hub: &Arc<Hub>) -> Vec<Value> {
    assert!(hub.settings_act(acts::SECTION, "", &spelled(Section::System), 0));
    assert!(hub.settings_act(acts::OPEN, "kernel", "about", 0));
    let mut out = vec![view(hub)];
    while hub.settings_act(acts::PAGE, "", "", 1) {
        out.push(view(hub));
    }
    out
}

/// The first page in language `tag` once the problems page did not open, its row telling the address.
fn missed(tag: &str) -> Value {
    let refuse = |_| Err(LinkError::Refused(REFUSED));
    let hub = of_version(RELEASED, tag, desk(None), refuse);
    let first = about_pages(&hub).len();
    (1..first).for_each(|_| assert!(hub.settings_act(acts::PAGE, "", "", -1)));
    noted(&hub, tag, MISSED)
}

/// The last page in language `tag` once the licences' folder, as an install names it, did not open: no fixture has a
/// reveal.
fn folder(tag: &str) -> Value {
    let licences = Path::new(APP_DIR_NAME).join(LICENCES_DIR);
    let hub = in_folder(RELEASED, tag, desk(None), |_| Ok(()), licences);
    about_pages(&hub);
    let mut v = noted(&hub, tag, PARTS);
    for r in v["rows"].as_array_mut().expect("rows") {
        if let Some(note) = r["note"]
            .as_str()
            .map(|n| n.replace(MAIN_SEPARATOR, SEPARATOR))
        {
            r["note"] = note.into();
        }
    }
    v
}

/// The page of `hub` once row `key` was pressed and its note came.
fn noted(hub: &Arc<Hub>, tag: &str, key: &str) -> Value {
    hub.settings_act(acts::PRESS, "kernel", key, 0);
    let until = Instant::now() + WAIT;
    let told = |v: &Value| {
        v["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .any(|r| r["key"] == key && !r["note"].is_null())
    };
    loop {
        let v = view(hub);
        if told(&v) {
            return v;
        }
        assert!(Instant::now() < until, "{tag}: {key}'s note never came");
        std::thread::yield_now();
    }
}

/// About's cases in language `tag`, by name.
pub fn cases(tag: &str) -> Vec<(String, Value)> {
    let mut built = about_pages(&of_version(UNRELEASED, tag, unreleased(), |_| Ok(())));
    assert_eq!(
        built.len(),
        1,
        "a development build's About page is one page"
    );
    vec![
        ("unreleased".to_owned(), built.remove(0)),
        ("missed".to_owned(), missed(tag)),
        ("folder".to_owned(), folder(tag)),
    ]
}
