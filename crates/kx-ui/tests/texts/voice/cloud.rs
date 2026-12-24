//! Voice typing's cloud texts in each language (ADR-0047): every cloud id the hub words has its text and the dropped
//! services' facts none, the owner's main words, each address fault and cloud reason its own line, and the region and
//! account notes. Money is in `money`, a card's fact with a service's own words in `own`, the reworded lines in
//! `approved`.

use crate::{all, lang};
use kx_module_api::ports::{
    AddressFault, CloudBand, CloudButton, CloudLine, CloudWhy, KeyCheck, LINK_SCHEME, Unavailable,
    VoiceLang,
};
use kx_ui::i18n::keys::{
    CARD_BILLS, CARD_LABELS, CARD_RULE, CLOUD_WORD, VOICE_ADDRESS, VOICE_ADDRESS_HINT,
    VOICE_ADDRESS_HINT_OWN, VOICE_ADDRESS_LINE, VOICE_BAND, VOICE_CARD, VOICE_CARD_ASK,
    VOICE_CARD_CONFIRM, VOICE_CARD_CUSTOM, VOICE_CARD_HOURS, VOICE_CARD_OLD, VOICE_CARD_ON,
    VOICE_CARD_READ_OLD, VOICE_CARD_READ_ON, VOICE_CARD_SUB, VOICE_CARD_UNTESTED, VOICE_CLOUD_FREE,
    VOICE_CLOUD_HOME, VOICE_CLOUD_MODEL, VOICE_CLOUD_OFF, VOICE_CLOUD_READY, VOICE_CLOUD_SUB,
    VOICE_CLOUD_SWITCH, VOICE_CUSTOM, VOICE_CUSTOM_LINE, VOICE_CUSTOM_SHORT, VOICE_KEEP_NOTHING,
    VOICE_KEY, VOICE_KEY_HINT, VOICE_KEY_LINE, VOICE_KEY_LINK, VOICE_KEY_SEALED, VOICE_LINE_SAVE,
    VOICE_LINE_SAVE_NAME, VOICE_MODEL_HINT, VOICE_MODEL_LINE, VOICE_MODEL_REFUSED, VOICE_MONEY_ANY,
    VOICE_NOTE_RENEWS, VOICE_NOTE_RENEWS_ON, VOICE_ON_BAR_CLOUD, VOICE_ON_DEVICE,
    VOICE_SEND_WARNING, VOICE_USE_LOCAL, address_fault_id, cloud_band_id, cloud_button_key,
    cloud_line_id, key_check_id, key_check_why,
};
use kx_ui::i18n::keys::{FACT_FREE, FACT_KEEPS, FACT_PRICE, FACT_TRAINS, fact_key};

/// Every cloud reason a note gives, chained by `after`.
fn whys() -> Vec<CloudWhy> {
    std::iter::successors(Some(CloudWhy::Net), after).collect()
}

/// The reason after `why`; its match names every reason, so a new one cannot miss its texts.
fn after(why: &CloudWhy) -> Option<CloudWhy> {
    Some(match why {
        CloudWhy::Net => CloudWhy::Key,
        CloudWhy::Key => CloudWhy::Credit,
        CloudWhy::Credit => CloudWhy::Account,
        CloudWhy::Account => CloudWhy::Region,
        CloudWhy::Region => CloudWhy::Allowance { renews_at: None },
        CloudWhy::Allowance { .. } => CloudWhy::Rate,
        CloudWhy::Rate => CloudWhy::TooBig,
        CloudWhy::TooBig => CloudWhy::Language(front("en")),
        CloudWhy::Language(_) => CloudWhy::Empty,
        CloudWhy::Empty => CloudWhy::Strange,
        CloudWhy::Strange => CloudWhy::Terms,
        CloudWhy::Terms => CloudWhy::Off,
        CloudWhy::Off => CloudWhy::Moved,
        CloudWhy::Moved => CloudWhy::NoLocal,
        CloudWhy::NoLocal => CloudWhy::Unseen,
        CloudWhy::Unseen => CloudWhy::Fault,
        CloudWhy::Fault => CloudWhy::Unavailable(Unavailable::KeepNothing),
        CloudWhy::Unavailable(Unavailable::KeepNothing) => return None,
    })
}

/// The language of code `iso`, named by Windows.
fn front(iso: &str) -> VoiceLang {
    VoiceLang {
        name: iso.to_owned(),
        iso: iso.to_owned(),
        rtl: iso == "ar",
        arabic: iso == "ar",
    }
}

/// The keys the hub builds for the cloud pages from no id.
const FIXED: [&str; 40] = [
    VOICE_CLOUD_SUB,
    VOICE_CLOUD_SWITCH,
    VOICE_CLOUD_OFF,
    VOICE_CLOUD_FREE,
    VOICE_CUSTOM,
    VOICE_CUSTOM_SHORT,
    VOICE_CUSTOM_LINE,
    VOICE_CLOUD_HOME,
    VOICE_CLOUD_READY,
    VOICE_CLOUD_MODEL,
    VOICE_CARD_SUB,
    VOICE_CARD_ON,
    VOICE_CARD_HOURS,
    VOICE_CARD_READ_ON,
    VOICE_CARD_OLD,
    VOICE_CARD_READ_OLD,
    VOICE_CARD_CONFIRM,
    VOICE_CARD_ASK,
    VOICE_CARD_CUSTOM,
    VOICE_CARD_UNTESTED,
    VOICE_MONEY_ANY,
    VOICE_KEY_LINE,
    VOICE_KEY_HINT,
    VOICE_KEY_SEALED,
    VOICE_ADDRESS_HINT,
    VOICE_ADDRESS_HINT_OWN,
    VOICE_MODEL_LINE,
    VOICE_MODEL_HINT,
    VOICE_MODEL_REFUSED,
    VOICE_LINE_SAVE,
    VOICE_KEEP_NOTHING,
    VOICE_ON_BAR_CLOUD,
    VOICE_ON_DEVICE,
    VOICE_USE_LOCAL,
    VOICE_SEND_WARNING,
    VOICE_NOTE_RENEWS,
    VOICE_NOTE_RENEWS_ON,
    "voice.cloud",
    VOICE_ADDRESS_LINE,
    VOICE_KEY_LINK,
];

/// Every key the hub builds for the cloud pages.
fn keys() -> Vec<String> {
    let mut keys: Vec<String> = FIXED.map(str::to_owned).into();
    keys.extend(CloudButton::ALL.map(|b| cloud_button_key(b).to_owned()));
    let page = CloudLine::ALL.into_iter().filter(|&l| l != CloudLine::Find);
    keys.extend(page.map(|l| format!("{VOICE_LINE_SAVE_NAME}{}", cloud_line_id(l))));
    keys.extend(
        KeyCheck::ALL
            .into_iter()
            .filter(|&c| key_check_why(c, None).is_none())
            .filter_map(key_check_id)
            .map(|id| format!("{VOICE_KEY}{id}")),
    );
    keys.extend(AddressFault::ALL.map(|f| format!("{VOICE_ADDRESS}{}", address_fault_id(f))));
    let bands = CloudBand::ALL.into_iter().filter(|&b| b != CloudBand::Off);
    keys.extend(bands.map(|b| format!("{VOICE_BAND}{}", cloud_band_id(b))));
    let labels = CARD_LABELS.into_iter().chain([CARD_BILLS, CARD_RULE]);
    keys.extend(labels.map(|l| format!("{VOICE_CARD}{l}")));
    keys
}

/// The card facts only the services dropped on 2026-12-10 used, and Gemini's single price before its range, by group.
const DROPPED: [(&str, &str); 12] = [
    (FACT_TRAINS, "opt-in"),
    (FACT_TRAINS, "switch"),
    (FACT_TRAINS, "unstated"),
    (FACT_KEEPS, "on-request"),
    (FACT_KEEPS, "stored"),
    (FACT_KEEPS, "deleted"),
    (FACT_KEEPS, "memory"),
    (FACT_FREE, "none"),
    (FACT_FREE, "first-buy"),
    (FACT_FREE, "first-month"),
    (FACT_PRICE, "range"),
    (FACT_PRICE, "paid-plain"),
];

#[test]
fn the_facts_only_the_dropped_services_used_have_no_text_left() {
    for t in all() {
        let left: Vec<String> = DROPPED
            .iter()
            .map(|(group, id)| fact_key(group, id))
            .filter(|k| t.has(k))
            .collect();
        assert!(left.is_empty(), "{}: {left:?}", t.lang().tag);
    }
}

#[test]
fn every_cloud_id_the_hub_words_has_its_text_in_each_language() {
    let keys = keys();
    for t in all() {
        let missing: Vec<&String> = keys.iter().filter(|k| !t.has(k)).collect();
        assert!(missing.is_empty(), "{}: {missing:?}", t.lang().tag);
        for why in whys() {
            let line = t.voice_cloud(&why);
            assert!(
                !line.starts_with(CLOUD_WORD),
                "{} {why:?}: {line}",
                t.lang().tag
            );
        }
    }
}

#[test]
fn the_cloud_pages_main_words_read_as_written_in_each_language() {
    let table = [
        (
            "voice.cloud",
            ["Cloud services", "Services cloud", "الخدمات السحابية"],
        ),
        (
            "cloud.switch",
            [
                "Use cloud services",
                "Utiliser les services cloud",
                "استخدام الخدمات السحابية",
            ],
        ),
        ("voice.mark-on", ["Ready", "Prêt", "جاهزة"]),
        ("cloud.custom-short", ["Custom", "Personnalisé", "مخصّص"]),
        (
            "voice.mark-needs-key",
            ["Needs a key", "Clé requise", "يلزم مفتاح"],
        ),
        (
            "voice.mark-untested",
            ["Untested", "Non testé", "غير مُختبَرة"],
        ),
        ("cloud.key-paste", ["Paste", "Coller", "لصق"]),
        ("cloud.key-test", ["Test", "Tester", "اختبار"]),
        ("cloud.card-confirm", ["Confirm", "Confirmer", "تأكيد"]),
        (
            "cloud.use-local",
            [
                "Use the local model",
                "Utiliser le modèle local",
                "استخدام النموذج المحلي",
            ],
        ),
    ];
    read_as_written(&table);
}

/// Checks that each key in `table` reads as its English, French and Arabic words.
pub(super) fn read_as_written(table: &[(&str, [&str; 3])]) {
    for (key, words) in table {
        for (tag, word) in ["en", "fr", "ar"].into_iter().zip(words) {
            let got = lang(tag).text(key);
            assert_eq!(got, *word, "{tag} {key}");
        }
    }
}

#[test]
fn each_address_fault_says_its_own_reason_and_the_custom_hint_shows_an_https_host() {
    for t in all() {
        let lines: Vec<String> = AddressFault::ALL
            .map(|f| t.voice_https(&format!("{VOICE_ADDRESS}{}", address_fault_id(f))))
            .into();
        let mut unique = lines.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), lines.len(), "{}: {lines:?}", t.lang().tag);
        let hint = t.voice_https(VOICE_ADDRESS_HINT);
        let host = hint.split(LINK_SCHEME).nth(1).unwrap_or_default();
        let name = host.split('/').next().unwrap_or_default();
        assert!(
            name.contains('.') && name.chars().any(char::is_alphabetic),
            "{hint}"
        );
    }
}

#[test]
fn each_cloud_reason_has_its_own_line_and_names_its_language() {
    for t in all() {
        let lines: Vec<String> = whys().iter().map(|w| t.voice_cloud(w)).collect();
        let mut unique = lines.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), lines.len(), "{}: {lines:?}", t.lang().tag);
    }
    let named = [
        ("en", "The service does not take English."),
        ("fr", "Le service n’écrit pas en anglais."),
        ("ar", "لا تقبل الخدمة اللغة الإنجليزية."),
    ];
    for (tag, want) in named {
        assert_eq!(
            lang(tag).voice_cloud(&CloudWhy::Language(front("en"))),
            want
        );
    }
}

/// The notes in English, French and Arabic for a service not offered in the user's country or region, one that asks for a
/// step on its site first, and a box in front that nobody named.
const NOTES: [(CloudWhy, [&str; 3]); 3] = [
    (
        CloudWhy::Region,
        [
            "The service is not offered in your country or region.",
            "Le service n’est pas proposé dans votre pays ou votre région.",
            "الخدمة غير متاحة في بلدك أو منطقتك.",
        ],
    ),
    (
        CloudWhy::Account,
        [
            "The service asks for a step on its site, such as a verification, a payment method or a spending cap.",
            "Le service demande une étape sur son site, comme une vérification, un moyen de paiement ou un plafond de dépenses.",
            "تطلب الخدمة خطوةً على موقعها، مثل التحقق أو وسيلة دفع أو حدٍّ للإنفاق.",
        ],
    ),
    (
        CloudWhy::Unseen,
        [
            "The system did not say which box is in front, so nothing was sent. Try again.",
            "Le système n’a pas indiqué quel champ est actif\u{a0}: rien n’a été envoyé. Réessayez.",
            "لم يحدّد النظام أي حقل هو النشط، فلم يُرسَل شيء. حاول مرة أخرى.",
        ],
    ),
];

#[test]
fn the_region_account_and_unseen_box_notes_say_why_nothing_came_of_it() {
    for (why, words) in NOTES {
        for (tag, want) in ["en", "fr", "ar"].into_iter().zip(words) {
            assert_eq!(lang(tag).voice_cloud(&why), want, "{tag} {why:?}");
        }
    }
}
