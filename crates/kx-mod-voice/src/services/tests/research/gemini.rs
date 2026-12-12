//! Gemini's row as its pages read 2026-11-17, again 2026-11-21 and on 2026-12-10 give it (research file `[N…]` lines):
//! its single JSON request to the Interactions API with the key in `x-goog-api-key`, its key test on the models list,
//! Gemini 3.5 Transcribe and Gemini Transcribe 1 with one BCP-47 code per keyboard language, pieces under its 20 MB
//! request cap, and its card: training on the free allowance with its warning, the paid tier's range by model for
//! light and heavy use, and its rule for the EEA and for age.

use super::*;
use kx_module_api::ports::KeyHeader;

/// Its warning's id, which says what the free allowance gives Google [N3][N4].
const FREE_USE: &str = "free-allowance";
/// The models it offers [N2], Transcribe 1 added on 2026-12-10 (aistudio.google.com/docs/transcribe).
const MODELS: [&str; 2] = ["models/gemini-3.5-transcribe", "models/gemini-transcribe-1"];
/// The codes it gets for the owner's three languages: Modern Standard Arabic's usual locale, which the hands-on check
/// accepted, then French and English.
const CODES: [(&str, &str); 3] = [("ar", "ar-SA"), ("fr", "fr-FR"), ("en", "en-US")];
/// The other BCP-47 codes its pages name [N1][N2], by keyboard language.
const NAMED: [(&str, &str); 3] = [("es", "es-ES"), ("hi", "hi-IN"), ("zh", "cmn-Hans-CN")];
/// Light and heavy use in cents a month on the paid tier [N3]: 15 and 60 hours from Transcribe 1's $0.0032 a minute
/// to 3.5's $0.005, read 2026-12-10.
const PRICES: [[u32; 2]; 2] = [[288, 450], [1152, 1800]];

/// The shipped row.
fn gemini() -> &'static Service {
    shipped().get("gemini").unwrap()
}

#[test]
fn it_posts_one_json_request_to_its_own_address_and_tests_its_key_on_the_models_list() {
    let row = gemini();
    assert_eq!(row.name.as_deref(), Some("Gemini"));
    assert_eq!(row.shape, CloudShape::Gemini, "no form [N1]");
    let shown = |url: Option<HttpsUrl>| url.map(|u| u.expose().to_owned());
    let address = "https://generativelanguage.googleapis.com/v1beta/interactions";
    assert_eq!(shown(row.url("")).as_deref(), Some(address), "[N1]");
    let test = "https://generativelanguage.googleapis.com/v1beta/models";
    assert_eq!(shown(row.test_url("")).as_deref(), Some(test), "[N8]");
    assert_eq!(
        row.header,
        KeyHeader::Named("x-goog-api-key".into()),
        "[N1]"
    );
    assert!(
        row.keep.is_none() && !row.other,
        "no keep-nothing switch, no Other line"
    );
    assert!(row.offered && !row.untested, "offered, its real key passed");
}

#[test]
fn it_offers_its_two_transcribe_models_with_one_bcp_47_code_per_language() {
    let ids: Vec<&str> = gemini().models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, MODELS, "[N2]");
    let names: Vec<&str> = gemini().models.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Gemini 3.5 Transcribe", "Gemini Transcribe 1"]);
    for model in &gemini().models {
        assert!(!model.keeps, "{}", model.id);
        for (lang, code) in CODES.into_iter().chain(NAMED) {
            assert_eq!(model.code(lang), Some(code), "{} {lang}", model.id);
        }
        let count = CODES.len() + NAMED.len();
        assert_eq!(
            model.langs.len(),
            count,
            "{}: no code its pages do not name",
            model.id
        );
    }
}

#[test]
fn its_pieces_last_about_7_minutes_and_two_go_at_once() {
    let l = gemini().limits;
    let pieces = (l.max_mb, l.max_s);
    assert_eq!(
        pieces,
        (14, 420),
        "about 14 MB or 7 min raw, under 20 MB a request [N6]"
    );
    let rates = (l.per_min, l.at_once);
    assert_eq!(
        rates,
        (10, 2),
        "its rates are not published [N5]: guesses for the live check"
    );
}

#[test]
fn its_card_warns_what_the_free_allowance_gives_google() {
    let facts = &gemini().facts;
    let trains = (facts.trains.id.as_str(), facts.trains.warn);
    assert_eq!(trains, (FREE_USE, true), "[N3]");
    let warn = facts.warn.as_ref().expect("a warning [N3][N4]");
    assert_eq!(
        (warn.id.as_str(), warn.args.len(), warn.warn),
        (FREE_USE, 0, true)
    );
}

#[test]
fn its_facts_are_its_pages_with_the_paid_tiers_keeping_and_price_range_and_its_rule() {
    let facts = &gemini().facts;
    let (y, m, d) = LATEST;
    assert_eq!(facts.read, Date::new(y, m, d).unwrap(), "read again");
    let host = facts.source.as_ref().map(HttpsUrl::host);
    assert_eq!(host, Some("aistudio.google.com"));
    let ids = [&facts.place, &facts.keeps, &facts.free].map(|f| f.id.as_str());
    assert_eq!(ids, ["unstated", "paid-limited", "no-card"], "[N3][N4][N5]");
    for (fact, [low, high]) in [&facts.light, &facts.heavy].into_iter().zip(PRICES) {
        let (high, low) = (usd(high), usd(low));
        let range = vec![("high", &high), ("low", &low)];
        assert_eq!(values(fact), ("paid-range", range), "{low:?} to {high:?}");
    }
    assert!(facts.bills.is_none());
    let rule = facts
        .rule
        .as_ref()
        .expect("its rule for the EEA and age [N4]");
    assert_eq!(
        (rule.id.as_str(), rule.args.len(), rule.warn),
        ("eea-paid-18", 0, false)
    );
}
