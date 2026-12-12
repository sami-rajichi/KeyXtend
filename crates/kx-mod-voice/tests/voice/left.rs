//! The first start after the P13.5 update: settings saved before it name the services, the `OpenRouter` model and the
//! local rows that left; each is dropped alone with one notice and one save, cloud on or off, and its language goes
//! local.

use std::collections::BTreeSet;

use kx_mod_voice::cloud::pick_text;
use kx_mod_voice::models::{Pick, table};
use kx_mod_voice::{ID, VoiceModule, VoiceSettings};
use kx_module_api::{Notice, NoticeArg, args, keys};
use kx_test_support::host::FakeHost;

use crate::module::{notices, picks};
use crate::rig::{Fakes, start, stop};

/// The local rows that left, each picked for a language it knew.
const ROWS: [(&str, &str); 3] = [
    ("fr", "cohere-q8"),
    ("ar", "cohere-arabic-q8"),
    ("de", "nemotron-0.6b-q8"),
];
/// The service that left while On, its model, and a language that model knew, picked.
const GONE_ON: (&str, &str, &str) = ("lemonfox", "whisper-large-v3", "es");
/// The services that left parked.
const GONE_PARKED: [&str; 4] = ["openai", "mistral", "together", "deepinfra"];
/// The services that stay On; the second is `OpenRouter`.
const STAY: [&str; 2] = ["groq", "openrouter"];
/// `OpenRouter`'s model that MAI-Transcribe 2.5 replaced, and a language it knew, picked.
const OLD_MAI: (&str, &str) = ("microsoft/mai-transcribe-2", "en");
/// The pick that stays: a staying local row that knows Italian.
const KEPT: (&str, &str) = ("it", "canary-v2-q8");
/// The day and terms number each entry was confirmed at, the first every row takes.
const CONFIRMED: (&str, u16) = ("2026-11-17", 1);

/// A services table holding a valid entry for each of `ids`.
fn entries(ids: &[&str]) -> toml::Value {
    let (day, terms) = CONFIRMED;
    let line = |id: &&str| format!("{id} = {{ on = {day}, terms = {terms} }}\n");
    let text: String = ids.iter().map(line).collect();
    toml::Value::Table(text.parse().unwrap())
}

/// The languages whose pick names something that left.
fn gone_langs() -> Vec<&'static str> {
    let rows = ROWS.iter().map(|(lang, _)| *lang);
    rows.chain([GONE_ON.2, OLD_MAI.1]).collect()
}

/// A host holding the settings saved before the update, with cloud on or off.
fn saved_before(cloud: bool) -> FakeHost {
    let mut host = Fakes::new().host();
    host.put("cloud", cloud.into());
    host.put("services", entries(&[GONE_ON.0, STAY[0], STAY[1]]));
    host.put("parked", entries(&GONE_PARKED));
    let mut pairs: Vec<(&str, String)> = ROWS.map(|(l, r)| (l, r.to_owned())).into();
    pairs.push((GONE_ON.2, pick_text(GONE_ON.0, GONE_ON.1)));
    pairs.push((OLD_MAI.1, pick_text(STAY[1], OLD_MAI.0)));
    pairs.push((KEPT.0, KEPT.1.to_owned()));
    let pairs: Vec<(&str, &str)> = pairs.iter().map(|(l, p)| (*l, p.as_str())).collect();
    host.put("picks", picks(&pairs));
    host
}

/// The module started once and stopped on the settings saved before the update; the notices it published.
fn started(cloud: bool) -> (FakeHost, Vec<Notice>) {
    let mut host = saved_before(cloud);
    let (heard, _guard) = notices(&host);
    let mut module = VoiceModule::new();
    assert!(start(&mut module, &mut host).is_ok(), "cloud {cloud}");
    stop(&mut module, &mut host);
    let heard = heard.lock().unwrap().clone();
    (host, heard)
}

/// The one settings notice the repair publishes, each dropped key named in sorted order.
fn reset_notice() -> Notice {
    let parked = GONE_PARKED.map(|id| format!("parked.{id}"));
    let langs = gone_langs().into_iter().map(|lang| format!("picks.{lang}"));
    let mut named: Vec<String> = parked.into_iter().chain(langs).collect();
    named.push(format!("services.{}", GONE_ON.0));
    named.sort();
    let mut notice = Notice::about(keys::SETTINGS_RESET, ID);
    notice.args.push((args::KEYS, NoticeArg::List(named)));
    notice
}

#[test]
fn the_first_start_drops_each_leaver_alone_with_one_notice_and_one_save() {
    let (host, heard) = started(true);
    assert_eq!(heard, [reset_notice()]);
    let keys = |t: &toml::Table| t.keys().cloned().collect::<BTreeSet<_>>();
    let written: Vec<_> = host.sink.writes().iter().map(|(_, t)| keys(t)).collect();
    let all = ["parked", "picks", "services"].map(String::from).into();
    assert_eq!(written, [all], "one save of every key the repair changed");
    let saved = host.sink.read_as::<VoiceSettings>().unwrap();
    assert_eq!(saved.services.keys().collect::<Vec<_>>(), STAY);
    assert!(saved.parked.is_empty());
    let kept: Vec<_> = (saved.picks.iter())
        .map(|(l, p)| (l.as_str(), p.as_str()))
        .collect();
    assert_eq!(kept, [KEPT]);
}

#[test]
fn with_cloud_off_the_same_start_drops_the_same_picks() {
    let (host, heard) = started(false);
    assert_eq!(heard, [reset_notice()], "ADR-0054 keeps only live picks");
    let saved = host.sink.read_as::<VoiceSettings>().unwrap();
    assert_eq!(saved.picks.keys().collect::<Vec<_>>(), [KEPT.0]);
}

#[test]
fn each_dropped_language_then_uses_its_default() {
    let (host, _) = started(true);
    let saved = host.sink.read_as::<VoiceSettings>().unwrap();
    let models = table().unwrap();
    for lang in gone_langs() {
        let default = models.default_for(lang).map(Pick::Row);
        assert_eq!(models.used(lang, &saved.picks), default, "{lang}");
    }
    let kept = models.used(KEPT.0, &saved.picks);
    assert!(matches!(kept, Some(Pick::Row(row)) if row.id == KEPT.1));
}
