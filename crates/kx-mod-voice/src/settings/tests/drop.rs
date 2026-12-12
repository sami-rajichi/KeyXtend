//! Each read of `[voice]` drops, alone and named, a service entry the table no longer takes or offers and a cloud pick
//! whose row or model the table no longer offers for its language; a pick merely waiting, with cloud or its service
//! Off, stays (ADR-0054), and nothing moves to a service by itself.

use super::*;
use crate::cloud::pick_text;
use crate::services::Service;
use crate::services::tests::{NOT_OFFERED, with_hidden};
use kx_module_api::ports::Date;

/// The day the entries below were confirmed.
fn day() -> Date {
    Date::new(2026, 11, 17).unwrap()
}

/// The defaults with cloud on.
fn on() -> VoiceSettings {
    let mut s = VoiceSettings::from_defaults().unwrap();
    s.cloud = true;
    s
}

/// An entry at the first terms number, which no row's is below, with `edit` applied.
fn entry(edit: impl FnOnce(&mut ServiceOn)) -> ServiceOn {
    let mut on = ServiceOn::new(day(), 1);
    edit(&mut on);
    on
}

/// An entry at the first terms number with `address` typed.
fn at(address: &str) -> ServiceOn {
    entry(|on| address.clone_into(&mut on.address))
}

/// Row `id` of the shipped table with the made-up hidden row.
fn row(id: &str) -> &'static Service {
    with_hidden().get(id).unwrap()
}

/// What a read of `s` drops under the shipped table with the made-up hidden row.
fn dropped(s: &mut VoiceSettings) -> Vec<String> {
    s.drop_bad_with(crate::models::table().unwrap(), with_hidden())
}

#[test]
fn a_bad_service_entry_is_dropped_alone_and_named() {
    let at_ten = "2026-11-17T10:00:00".parse().unwrap();
    let own_host = format!("https://{}/v1", row("groq").url("").unwrap().host());
    let bad = [
        ("ovhcloud", entry(|_| {})),
        ("groq", entry(|on| on.terms = 0)),
        ("groq", entry(|on| on.terms = row("groq").terms + 1)),
        ("groq", entry(|on| on.on = at_ten)),
        ("groq", at(&own_host)),
        ("custom", at("http://stt.example.com/v1")),
        ("custom", at("https://192.168.1.20/v1")),
        ("custom", entry(|on| on.model = "a//b".into())),
    ];
    for (id, one) in bad {
        let mut s = on();
        let other = if id == "groq" { "custom" } else { "groq" };
        s.services.insert(other.into(), entry(|_| {}));
        s.services.insert(id.into(), one);
        assert_eq!(s.drop_bad(), [format!("services.{id}")], "{id}");
        let kept: Vec<_> = s.services.keys().collect();
        assert_eq!(kept, [other], "{id}: the other stays");
    }
}

#[test]
fn an_odd_id_names_the_whole_key_and_a_second_read_drops_nothing() {
    let mut s = on();
    s.services.insert(
        "groq".into(),
        entry(|on| on.model = "whisper-large-v4".into()),
    );
    s.services.insert(
        "custom".into(),
        at("https://stt.example.com/v1/audio/transcriptions"),
    );
    s.services.insert("Odd Id".into(), entry(|_| {}));
    assert_eq!(
        s.drop_bad(),
        ["services"],
        "an id that is no name names the whole key"
    );
    assert_eq!(s.services.keys().collect::<Vec<_>>(), ["custom", "groq"]);
    assert!(s.drop_bad().is_empty(), "a second read drops nothing");
}

#[test]
fn a_cloud_pick_stays_only_while_it_names_a_service_on_and_a_model_for_its_language() {
    let mut s = on();
    s.services.insert("groq".into(), entry(|_| {}));
    let mut custom = at("https://stt.example.com/v1/audio/transcriptions");
    custom.model = "my-model".into();
    s.services.insert("custom".into(), custom);
    let (groq, hidden) = (&row("groq").models, &row(NOT_OFFERED[0]).models[0].id);
    let (first, last) = (&groq[0].id, &groq[groq.len() - 1].id);
    let picks = [
        ("fr", pick_text("groq", first)),
        ("ar", pick_text("groq", last)),
        ("en", "custom:my-model".into()),
        ("nl", "canary-v2-q8".into()),
        ("de", pick_text("groq", &format!("{first}-gone"))),
        ("es", pick_text(NOT_OFFERED[0], hidden)),
        ("it", "custom:other-model".into()),
        ("pt", "groq:".into()),
        ("tlh", pick_text("groq", first)),
    ];
    s.picks = picks.map(|(l, p)| (l.to_owned(), p)).into();
    let named = ["picks.de", "picks.es", "picks.it", "picks.pt", "picks.tlh"];
    assert_eq!(dropped(&mut s), named);
    assert_eq!(s.picks.keys().collect::<Vec<_>>(), ["ar", "en", "fr", "nl"]);
    s.cloud = false;
    assert!(dropped(&mut s).is_empty(), "ADR-0054: cloud off keeps them");
    assert_eq!(
        s.picks.keys().collect::<Vec<_>>(),
        ["ar", "en", "fr", "nl"],
        "every pick waits for Cloud On"
    );
    assert_eq!(
        s.services.len(),
        2,
        "the confirmations stay for the next time cloud is on"
    );
}

#[test]
fn a_saved_entry_of_a_row_not_offered_drops_alone_and_its_picks_go_back_to_local() {
    let models = crate::models::table().unwrap();
    for id in NOT_OFFERED {
        let mut s = on();
        s.services.insert("groq".into(), entry(|_| {}));
        s.services.insert(id.into(), entry(|_| {}));
        let model = row(id)
            .models
            .iter()
            .find(|m| m.code("fr").is_some())
            .unwrap();
        let picks = [
            ("fr", pick_text(id, &model.id)),
            ("en", pick_text("groq", &row("groq").models[0].id)),
            ("nl", "canary-v2-q8".into()),
        ];
        s.picks = picks.map(|(l, p)| (l.to_owned(), p)).into();
        let named = ["picks.fr".to_owned(), format!("services.{id}")];
        assert_eq!(dropped(&mut s), named, "{id}: no crash, each named");
        assert_eq!(s.services.keys().collect::<Vec<_>>(), ["groq"], "{id}");
        assert_eq!(s.picks.keys().collect::<Vec<_>>(), ["en", "nl"], "{id}");
        let local = models.default_for("fr").map(crate::models::Pick::Row);
        assert_eq!(
            models.used("fr", &s.picks),
            local,
            "{id}: French goes local"
        );
        assert!(
            dropped(&mut s).is_empty(),
            "{id}: a second read drops nothing"
        );
    }
}

#[test]
fn a_listed_pick_of_a_service_merely_off_stays_unnamed_for_that_services_confirm() {
    let mut s = on();
    let pick = pick_text("groq", &row("groq").models[0].id);
    s.picks.insert("fr".into(), pick.clone());
    assert!(s.drop_bad().is_empty(), "owner, 2026-11-21: it waits");
    assert!(s.picks.contains_key("fr"));
    s.services.insert("groq".into(), entry(|on| on.terms = 0));
    let stale = ["services.groq"];
    assert_eq!(s.drop_bad(), stale, "ADR-0054: its listed pick waits");
    assert_eq!(s.picks.get("fr"), Some(&pick));
    s.cloud = false;
    assert!(s.drop_bad().is_empty(), "ADR-0054: cloud off keeps it");
}

#[test]
fn a_stale_entry_takes_only_the_typed_picks_its_lines_held() {
    let mut s = on();
    let typed = |on: &mut ServiceOn| {
        on.address = "https://stt.example.com/v1/audio/transcriptions".into();
        on.model = "my-model".into();
        on.terms = 0;
    };
    s.services.insert("custom".into(), entry(typed));
    s.picks.insert("en".into(), "custom:my-model".into());
    assert_eq!(s.drop_bad(), ["picks.en", "services.custom"]);
}

/// Custom's entry with its address and model typed, and its pick for English.
fn custom_typed(s: &mut VoiceSettings) -> ServiceOn {
    s.picks.insert("en".into(), "custom:my-model".into());
    entry(|on| {
        on.address = "https://stt.example.com/v1/audio/transcriptions".into();
        on.model = "my-model".into();
    })
}

#[test]
fn a_parked_entry_and_its_typed_pick_stay_with_cloud_on_or_off() {
    let mut s = on();
    let parked = custom_typed(&mut s);
    s.parked.insert("custom".into(), parked);
    assert!(s.drop_bad().is_empty(), "ADR-0054 decision 4: they wait");
    s.cloud = false;
    assert!(s.drop_bad().is_empty(), "cloud off keeps them too");
    assert!(s.parked.contains_key("custom") && s.picks.contains_key("en"));
}

#[test]
fn a_parked_entry_is_checked_as_an_on_one_and_named_alone() {
    let bad = [
        ("custom", at("http://stt.example.com/v1")),
        ("custom", entry(|on| on.model = "a//b".into())),
        ("groq", entry(|on| on.terms = 0)),
        (NOT_OFFERED[0], entry(|_| {})),
    ];
    for (id, one) in bad {
        let mut s = on();
        s.parked.insert("elevenlabs".into(), entry(|_| {}));
        s.parked.insert(id.into(), one);
        assert_eq!(dropped(&mut s), [format!("parked.{id}")], "{id}");
        assert_eq!(s.parked.keys().collect::<Vec<_>>(), ["elevenlabs"], "{id}");
    }
}

#[test]
fn a_service_both_on_and_parked_keeps_the_on_entry() {
    let mut s = on();
    let typed = custom_typed(&mut s);
    s.services.insert("custom".into(), typed);
    s.parked.insert("custom".into(), entry(|_| {}));
    assert_eq!(s.drop_bad(), ["parked.custom"]);
    assert_eq!(s.services["custom"].model, "my-model");
    s.services.insert("custom".into(), entry(|on| on.terms = 0));
    let parked = custom_typed(&mut s);
    s.parked.insert("custom".into(), parked);
    assert_eq!(
        s.drop_bad(),
        ["services.custom"],
        "a bad On entry leaves the parked one"
    );
    assert!(s.parked.contains_key("custom") && s.picks.contains_key("en"));
}

#[test]
fn a_typed_rows_pick_goes_while_no_address_is_typed() {
    let mut s = on();
    s.services
        .insert("custom".into(), entry(|on| on.model = "my-model".into()));
    s.picks.insert("en".into(), "custom:my-model".into());
    assert_eq!(s.drop_bad(), ["picks.en"], "edge 13: nowhere to send it");
    assert!(s.services.contains_key("custom"), "the confirmation stays");
}
