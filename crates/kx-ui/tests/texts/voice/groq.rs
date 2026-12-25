//! Groq's free allowance in each language, read from its own row: the day's hours and requests, whichever comes first,
//! with each number's noun agreeing with it.

use crate::lang;
use kx_mod_voice::services::table;
use kx_module_api::ports::{Fact, FactArg, FactValue};
use kx_ui::i18n::keys::FACT_FREE;

/// The UI languages, in the order the tables give their words.
const TAGS: [&str; 3] = ["en", "fr", "ar"];

/// The row's own allowance in English, French and Arabic.
const SHIPPED: [&str; 3] = [
    "2 hours or 100 requests a day, whichever comes first",
    "2\u{a0}heures ou 100\u{a0}requêtes par jour, au premier des deux atteint",
    "ساعتان أو 100 طلب يوميًا، أيهما أسبق",
];

/// Other numbers of both and how the sentence starts.
const AGREES: [(u32, [&str; 3]); 3] = [
    (
        1,
        [
            "1 hour or 1 request a day",
            "1\u{a0}heure ou 1\u{a0}requête par jour",
            "ساعة واحدة أو طلب واحد يوميًا",
        ],
    ),
    (
        3,
        [
            "3 hours or 3 requests a day",
            "3\u{a0}heures ou 3\u{a0}requêtes par jour",
            "3 ساعات أو 3 طلبات يوميًا",
        ],
    ),
    (
        11,
        [
            "11 hours or 11 requests a day",
            "11\u{a0}heures ou 11\u{a0}requêtes par jour",
            "11 ساعة أو 11 طلبًا يوميًا",
        ],
    ),
];

/// The free allowance of `n` hours or `n` requests a day.
fn daily(n: u32) -> Fact {
    let count = |name: &str| FactArg {
        name: name.to_owned(),
        value: FactValue::Count(n),
    };
    Fact {
        id: "daily".to_owned(),
        args: vec![count("hours"), count("requests")],
        warn: false,
    }
}

#[test]
fn its_own_rows_allowance_reads_in_each_language() {
    let row = table().expect("the services table").get("groq");
    let free = &row.expect("its row").facts.free;
    for (tag, want) in TAGS.into_iter().zip(SHIPPED) {
        assert_eq!(lang(tag).voice_fact(FACT_FREE, free).text, want, "{tag}");
    }
}

#[test]
fn the_hours_and_requests_agree_with_their_number() {
    for (n, words) in AGREES {
        for (tag, want) in TAGS.into_iter().zip(words) {
            let said = lang(tag).voice_fact(FACT_FREE, &daily(n)).text;
            assert!(said.starts_with(want), "{tag} {n}: {said}");
        }
    }
}
