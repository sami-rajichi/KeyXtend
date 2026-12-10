//! The list sub-pages' views the Qt Quick tests draw (`qmltest/fixtures/settingslists.js`), as the hub writes them in
//! each language: the apps list, its Add view of the apps open now and with one ticked, the list naming the pick Add
//! (n) left out, the email endings, the typed line empty and with each check, and Features on or off with one feature
//! in each state and the note of one starting; and the most slots a page holds.

use crate::pages::owners;
use crate::qml::{HEAD, LANGS, fixture, var};
use crate::rule::{Rule, endings};
use crate::settingsview::{defaults, opened, view};
use kx_mod_predict::DOMAINS;
use kx_module_api::page::{Control, SubPage};
use kx_module_api::ports::{Feature, FeatureState, OwnerSection, Pixels, SettingsDesk};
use kx_module_api::{ModuleId, Redacted, SettingsError};
use kx_platform::ui::OpenApp;
use kx_ui::i18n::keys::SET_REFUSED;
use kx_ui::i18n::spelled;
use kx_ui::{Hub, SettingsWake, UiSettings, settings_acts as acts};
use serde_json::{Map, Value};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;
use toml::Table;

/// The fixture's file name.
pub const FILE: &str = "settingslists.js";
/// The keyboard owner and its list of apps; the app the ticked view ticks, and the one the owner's check refuses.
const OWNER: &str = "keyboard";
const APPS: &str = "key_apps";
const TICK: &str = "game.exe";
const REFUSE: &str = "notes.exe";
/// The endings' owner and key, and what the typed line takes in turn; the limit is the predict module's own.
const ENDINGS: (&str, &str) = ("predict", "domains");
const TYPED: [(&str, &str); 3] = [
    ("bad", "proton"),
    ("listed", "GMAIL.com"),
    ("ok", "proton.me"),
];
/// The longest the fixture waits for the open apps.
const WAIT: Duration = Duration::from_secs(10);
/// The `[ui]` key of the slots a page holds.
const PAGE_ROWS: &str = "page_rows";
/// The words the endings' rule refuses a change with.
const REFUSED: &str = "refused by the fixture's endings rule";

/// The apps open now in every text hub, front first, each titled; the first has its window's icon.
pub fn open_now() -> Vec<OpenApp> {
    let app = |id: &str, title: &str, icon: bool| OpenApp {
        id: id.into(),
        title: Redacted::new(title.into()),
        icon: icon.then(|| Pixels::new(1, 1, vec![0; 4], 1).expect("a pixel")),
    };
    vec![
        app("notes.exe", "Shopping list - Notes", true),
        app("scrcpy.exe", "Phone screen", false),
        app(TICK, "Space game", false),
    ]
}

/// Every owner on its defaults, the endings checked as the predict module does, posting one feature in each state.
struct Posted {
    desk: Arc<dyn SettingsDesk>,
    rule: Rule,
}

impl SettingsDesk for Posted {
    fn sections(&self) -> Vec<OwnerSection> {
        self.desk.sections()
    }

    fn try_values(&self, owner: ModuleId, changes: &Table) -> Result<(), SettingsError> {
        self.desk.try_values(owner, changes)?;
        let found = self.sections().into_iter().find(|o| o.owner == owner);
        let mut values = found.map(|o| o.values).unwrap_or_default();
        values.extend(changes.clone());
        let ok = (self.rule)(owner, &values);
        ok.then_some(())
            .ok_or_else(|| SettingsError::Invalid(REFUSED.into()))
    }

    fn features(&self) -> Vec<Feature> {
        features()
            .into_iter()
            .map(|(id, state)| Feature { id, state })
            .collect()
    }
}

/// Six real owners' ids, each in one state, the second waiting for the fourth, which failed.
fn features() -> Vec<(ModuleId, FeatureState)> {
    let ids: Vec<ModuleId> = ["mouse", "voice", "predict", "clipboard", "power", "scroll"]
        .map(ModuleId::new)
        .to_vec();
    let states = [
        FeatureState::On,
        FeatureState::Waits(ids[3]),
        FeatureState::KeptOff,
        FeatureState::Failed,
        FeatureState::Blocked,
        FeatureState::Off,
    ];
    ids.into_iter().zip(states).collect()
}

/// The owner, key and section of the row that opens Features on or off.
fn features_row() -> (String, String, String) {
    let opens = |o: crate::pages::Owner| {
        let row = o
            .page
            .rows
            .into_iter()
            .find(|r| r.control == Control::Opens(SubPage::Features))?;
        Some((o.id, row.key, spelled(row.section)))
    };
    owners()
        .into_iter()
        .find_map(opens)
        .expect("a row opens the features")
}

/// Clicks `kind` with `owner`, `key` and `arg`, which must act.
fn click(hub: &Arc<Hub>, kind: &str, owner: &str, key: &str) {
    assert!(hub.settings_act(kind, owner, key, 0), "{kind} {key}");
}

/// A check like the keyboard's that refuses a list of apps holding `REFUSE`.
fn keeps_out(owner: ModuleId, values: &Table) -> bool {
    let apps = values.get(APPS).and_then(toml::Value::as_array);
    let refused = apps.is_some_and(|l| l.iter().any(|a| a.as_str() == Some(REFUSE)));
    owner.as_str() != OWNER || !refused
}

/// Each list view in language `tag`, by the name the tests read it under.
fn views(tag: &str) -> Value {
    let rule = endings(Box::new(keeps_out), usize::from(*DOMAINS.end()));
    let hub = opened(
        tag,
        Arc::new(Posted {
            desk: defaults(),
            rule,
        }),
    );
    let (tell, heard) = channel();
    hub.set_settings_waker(Box::new(move |w| {
        let _ = (w == SettingsWake::View).then(|| tell.send(()));
    }));
    let found = |hub: &Arc<Hub>| loop {
        let v = view(hub);
        if v["apps"]["loading"] == false {
            return v;
        }
        heard.recv_timeout(WAIT).expect("the open apps come");
    };
    let mut out = Map::new();
    click(&hub, acts::SECTION, "", OWNER);
    click(&hub, acts::OPEN, OWNER, APPS);
    out.insert("apps".into(), found(&hub));
    click(&hub, acts::ADD, "", "");
    out.insert("adding".into(), found(&hub));
    click(&hub, acts::APP, "", TICK);
    out.insert("ticked".into(), view(&hub));
    click(&hub, acts::APP, "", REFUSE);
    click(&hub, acts::ADD, "", "");
    out.insert("left".into(), found(&hub));
    lists(&hub, &mut out);
    let (owner, key, section) = features_row();
    click(&hub, acts::SECTION, "", &section);
    click(&hub, acts::OPEN, &owner, &key);
    out.insert("features".into(), view(&hub));
    let t = hub.i18n();
    let waited = t.name_of("module", features()[3].0.as_str());
    out.insert("starting".into(), Value::String(t.set_starting(&waited)));
    Value::Object(out)
}

/// The email endings, then the typed line empty and with each check, into `out`.
fn lists(hub: &Arc<Hub>, out: &mut Map<String, Value>) {
    click(hub, acts::SECTION, "", ENDINGS.0);
    click(hub, acts::OPEN, ENDINGS.0, ENDINGS.1);
    out.insert("endings".into(), view(hub));
    click(hub, acts::ADD, "", "");
    out.insert("typed".into(), view(hub));
    for (name, text) in TYPED {
        click(hub, acts::TYPE, "", text);
        out.insert(name.into(), view(hub));
    }
}

/// The most slots a page holds, `[ui] page_rows` at the top its own check takes, for the tests that fill a page.
fn most_rows() -> usize {
    let takes = |n: usize| {
        let mut t: Table = kx_ui::SPEC.defaults.parse().expect("the [ui] defaults");
        let n = i64::try_from(n).expect("a small count");
        t.insert(PAGE_ROWS.into(), toml::Value::Integer(n));
        (kx_ui::SPEC.validate)(&t).is_ok()
    };
    let mut most = UiSettings::from_defaults().expect("the defaults").page_rows;
    while takes(most + 1) {
        most += 1;
    }
    most
}

#[test]
fn the_settings_lists_fixture_matches_the_hub() {
    let all = LANGS.iter().map(|t| ((*t).to_owned(), views(t)));
    let text = format!(
        "{HEAD}{}{}",
        var("views", &Value::Object(all.collect()), false),
        var("rows", &Value::from(most_rows()), false)
    );
    fixture(FILE.to_owned(), &text);
}

#[test]
fn a_pick_add_n_left_out_is_named_and_counted_apart_from_a_value_refused() {
    for t in crate::all() {
        let tag = t.lang().tag;
        let (one, more) = (t.set_left_out(1, TICK), t.set_left_out(3, TICK));
        assert!(one.contains(TICK) && more.contains(TICK), "{tag}: names it");
        assert!(more.contains('3') && one != more, "{tag}: counts them");
        assert_ne!(one, t.text(SET_REFUSED), "{tag}: not the unchanged words");
    }
}

#[test]
fn the_left_view_names_the_pick_the_check_refused_and_lists_the_other() {
    for tag in LANGS {
        let v = views(tag);
        let left = &v["left"];
        let names: Vec<&Value> = left["apps"]["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .map(|r| &r["name"])
            .collect();
        assert!(names.contains(&&Value::from(TICK)), "{tag}: {names:?}");
        assert!(!names.contains(&&Value::from(REFUSE)), "{tag}: {names:?}");
        let note = left["note"].as_str().expect("a note");
        assert!(note.contains(REFUSE), "{tag}: {note}");
    }
}
