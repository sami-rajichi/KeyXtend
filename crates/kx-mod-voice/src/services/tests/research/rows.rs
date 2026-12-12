//! The shipped upload-form rows as their pages read 2026-11-17 give them, some again 2026-11-21 and `OpenRouter`'s
//! models and prices on 2026-12-10 (research file `[X]` lines): every row offered with Groq first, each row's address,
//! key test, form and paywall, its models with the code each wants for English, French and Arabic, and its prices.

use super::*;
use kx_module_api::ports::{Fact, KeyHeader};

/// What a shipped form row sends: its address and key test (`None` for none, or typed), whether a 403 is its paywall,
/// its models, and whether it has an Other model line.
struct Want {
    id: &'static str,
    address: Option<&'static str>,
    test: Option<&'static str>,
    paywall: bool,
    models: &'static [&'static str],
    other: bool,
}

/// `OpenRouter`'s Whisper models, and the models the owner's 2026-12-10 choice added or moved to.
const TURBO: &str = "openai/whisper-large-v3-turbo";
const LARGE: &str = "openai/whisper-large-v3";
const MAI: &str = "microsoft/mai-transcribe-2.5";
const VOXTRAL_SMALL: &str = "mistralai/voxtral-small-transcribe-3-0";
const QWEN: &str = "qwen/qwen-audio-3.1-asr-flash";

/// The form rows in the table's order (design "Connections and services").
const WANTS: [Want; 3] = [
    // [G1][G3]
    Want {
        id: "groq",
        address: Some("https://api.groq.com/openai/v1/audio/transcriptions"),
        test: Some("https://api.groq.com/openai/v1/models"),
        paywall: false,
        models: &["whisper-large-v3-turbo", "whisper-large-v3"],
        other: true,
    },
    Want {
        id: "custom",
        address: None,
        test: None,
        paywall: false,
        models: &[],
        other: true,
    },
    // [R1][R2][R3][R7]: a 403 is a key's spending cap; MAI 2.5 in 2's place, then the two models added.
    Want {
        id: "openrouter",
        address: Some("https://openrouter.ai/api/v1/audio/transcriptions"),
        test: Some("https://openrouter.ai/api/v1/key"),
        paywall: true,
        models: &[
            TURBO,
            LARGE,
            "openai/gpt-transcribe",
            MAI,
            "mistralai/voxtral-mini-transcribe-3-0",
            VOXTRAL_SMALL,
            QWEN,
        ],
        other: true,
    },
];

/// Text `url` as written, if any.
fn shown(url: Option<HttpsUrl>) -> Option<String> {
    url.map(|u| u.expose().to_owned())
}

#[test]
fn every_row_is_offered_groq_first_as_the_owner_tests_each_by_hand() {
    let ids: Vec<&str> = shipped().offered().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, OFFERED, "ADR-0050");
    let all: Vec<&str> = shipped().rows().iter().map(|r| r.id.as_str()).collect();
    let want: Vec<&str> = WANTS.iter().map(|w| w.id).chain(SHAPED).collect();
    assert_eq!(all, want, "the form rows in order, then the others");
}

#[test]
fn each_form_row_posts_to_its_own_address_and_tests_its_key_there() {
    for w in &WANTS {
        let row = shipped().get(w.id).unwrap();
        assert_eq!(shown(row.url("")).as_deref(), w.address, "{}", w.id);
        assert_eq!(shown(row.test_url("")).as_deref(), w.test, "{}", w.id);
        assert_eq!(row.header, KeyHeader::Bearer, "{}", w.id);
        let CloudShape::Form(form) = &row.shape else {
            panic!("{}: a form", w.id)
        };
        let fields = (form.lang.as_str(), form.list, form.paywall);
        assert_eq!(fields, ("language", false, w.paywall), "{}", w.id);
        assert_eq!(form.region, None, "{}: no row names a region code", w.id);
        let models: Vec<&str> = row.models.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(
            (models, row.other),
            (w.models.to_vec(), w.other),
            "{}",
            w.id
        );
    }
}

/// Each row's model and the code it wants for English, French and Arabic.
type Codes = (&'static str, &'static str, [&'static str; 3]);

/// The codes the pages give: ISO 639-1 [G1][R1], each new model's read 2026-12-10 and confirmed at the live check.
const CODES: [Codes; 6] = [
    ("groq", "whisper-large-v3-turbo", ["en", "fr", "ar"]),
    ("openrouter", TURBO, ["en", "fr", "ar"]),
    ("openrouter", MAI, ["en", "fr", "ar"]),
    (
        "openrouter",
        "mistralai/voxtral-mini-transcribe-3-0",
        ["en", "fr", "ar"],
    ),
    ("openrouter", VOXTRAL_SMALL, ["en", "fr", "ar"]),
    ("openrouter", QWEN, ["en", "fr", "ar"]),
];

#[test]
fn each_model_wants_the_code_its_page_gives_for_english_french_and_arabic() {
    for (id, model, want) in CODES {
        let m = shipped().get(id).unwrap().model(model).unwrap();
        let got = ["en", "fr", "ar"].map(|l| m.code(l));
        assert_eq!(got, want.map(Some), "{id} {model}");
    }
}

/// `OpenRouter`'s new models by their shown names, as each model's page names it (read 2026-12-10).
const NAMES: [(&str, &str); 3] = [
    (MAI, "MAI-Transcribe 2.5"),
    (VOXTRAL_SMALL, "Voxtral Small Transcribe 3"),
    (QWEN, "Qwen-Audio-3.1-ASR Flash"),
];

#[test]
fn openrouters_new_models_show_their_pages_names() {
    let router = shipped().get("openrouter").unwrap();
    for (id, name) in NAMES {
        let shown = router.model(id).map(|m| m.name.as_str());
        assert_eq!(shown, Some(name), "{id}");
    }
}

/// A price fact's id and its amounts in hundredths, by name: a fee in hundredths of a percent.
fn amounts(fact: &Fact) -> (&str, Vec<(&str, u32)>) {
    let value = |v: &FactValue| match v {
        FactValue::Money { amount, .. } | FactValue::Number(amount) => amount.0,
        other => panic!("a price, not {other:?}"),
    };
    let args = fact.args.iter().map(|a| (a.name.as_str(), value(&a.value)));
    (fact.id.as_str(), args.collect())
}

/// `OpenRouter`'s light and heavy prices, read again 2026-12-10 [R3]: Whisper Turbo's to GPT Transcribe's, dearest
/// first, plus the fee; Qwen-Audio's price by the token is left out, as its tokens an hour are not stated.
const PRICES: [(&str, [u32; 2], [u32; 2]); 1] = [("openrouter", [405, 16], [1620, 65])];

#[test]
fn each_rows_prices_are_its_pages_numbers_for_light_and_heavy_use() {
    for (id, light, heavy) in PRICES {
        let facts = &shipped().get(id).unwrap().facts;
        for (fact, [high, low]) in [(&facts.light, light), (&facts.heavy, heavy)] {
            let want = vec![("fee", 550), ("high", high), ("low", low)];
            assert_eq!(amounts(fact), ("range-fee", want), "{id}");
        }
    }
}

#[test]
fn openrouters_piece_lasts_its_60_second_upstream_timeout() {
    // [R1]: "Upstream timeout is 60 s per request", so a longer recording goes in pieces.
    assert_eq!(shipped().get("openrouter").unwrap().limits.max_s, 60);
}
