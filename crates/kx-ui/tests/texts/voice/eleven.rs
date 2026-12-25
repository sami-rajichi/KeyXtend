//! `ElevenLabs`' card in each language (research [E1] to [E7]): training by default, its history kept, the free
//! allowance in minutes agreeing with its number, its light and heavy prices by the hour, its own warning naming the
//! profile menu before the switch's own labels while the shared one names none, its mark and first sentence written
//! once with the shared ones, and the free plan's rule under its own label.

use crate::lang;
use kx_mod_voice::services::table;
use kx_module_api::ports::{Fact, FactArg, FactValue, Hundredths};
use kx_ui::find;
use kx_ui::i18n::keys::{
    CARD_RULE, FACT_FREE, FACT_KEEPS, FACT_PRICE, FACT_RULE, FACT_TRAINS, FACT_WARN, VOICE_CARD,
    warn_mark_key,
};

/// The UI languages, in the order the tables give their words.
const TAGS: [&str; 3] = ["en", "fr", "ar"];

/// Each fact's group, its id and its words in English, French and Arabic.
const LINES: [(&str, &str, [&str; 3]); 3] = [
    (
        FACT_TRAINS,
        "default",
        [
            "Used for training by default",
            "Utilisée pour l’entraînement par défaut",
            "يُستخدم للتدريب افتراضيًا",
        ],
    ),
    (
        FACT_KEEPS,
        "history",
        [
            "Your history, by default; keeping nothing is for Enterprise plans only",
            "Votre historique, par défaut\u{a0}; ne rien garder est réservé aux offres Enterprise",
            "سجلّك افتراضيًا، وعدم الاحتفاظ بأي شيء متاح لخطط المؤسسات فقط",
        ],
    ),
    (
        FACT_RULE,
        "non-commercial",
        [
            "Without a paid subscription, non-commercial use only, with attribution when you share",
            "Sans abonnement payant, usage non commercial uniquement, avec mention de la source en cas de partage",
            "من دون اشتراك مدفوع، للاستخدام غير التجاري فقط، مع نسب المحتوى إلى الخدمة عند مشاركته",
        ],
    ),
];

/// The free allowance of `n` minutes a month.
fn minutes(n: u32) -> Fact {
    let count = FactArg {
        name: "minutes".to_owned(),
        value: FactValue::Count(n),
    };
    Fact {
        id: "minutes-month".to_owned(),
        args: vec![count],
        warn: false,
    }
}

/// Minutes a month and their words: Arabic's noun agrees with its number, after "من" in the genitive.
const MINUTES: [(u32, [&str; 3]); 5] = [
    (
        1,
        [
            "From 1 minute a month; its pages differ",
            "À partir de 1\u{a0}minute par mois\u{a0}; ses pages diffèrent",
            "ابتداءً من دقيقة واحدة شهريًا، وتختلف صفحات الخدمة في ذلك",
        ],
    ),
    (
        2,
        [
            "From 2 minutes a month; its pages differ",
            "À partir de 2\u{a0}minutes par mois\u{a0}; ses pages diffèrent",
            "ابتداءً من دقيقتين شهريًا، وتختلف صفحات الخدمة في ذلك",
        ],
    ),
    (
        3,
        [
            "From 3 minutes a month; its pages differ",
            "À partir de 3\u{a0}minutes par mois\u{a0}; ses pages diffèrent",
            "ابتداءً من 3 دقائق شهريًا، وتختلف صفحات الخدمة في ذلك",
        ],
    ),
    (
        30,
        [
            "From 30 minutes a month; its pages differ",
            "À partir de 30\u{a0}minutes par mois\u{a0}; ses pages diffèrent",
            "ابتداءً من 30 دقيقة شهريًا، وتختلف صفحات الخدمة في ذلك",
        ],
    ),
    (
        100,
        [
            "From 100 minutes a month; its pages differ",
            "À partir de 100\u{a0}minutes par mois\u{a0}; ses pages diffèrent",
            "ابتداءً من 100 دقيقة شهريًا، وتختلف صفحات الخدمة في ذلك",
        ],
    ),
];

#[test]
fn its_training_history_and_rule_read_in_each_language() {
    for (group, id, words) in LINES {
        let fact = Fact {
            id: id.to_owned(),
            args: Vec::new(),
            warn: false,
        };
        for (tag, want) in TAGS.into_iter().zip(words) {
            assert_eq!(lang(tag).voice_fact(group, &fact).text, want, "{tag} {id}");
        }
    }
}

#[test]
fn the_free_minutes_agree_with_their_number() {
    for (n, words) in MINUTES {
        for (tag, want) in TAGS.into_iter().zip(words) {
            let said = lang(tag).voice_fact(FACT_FREE, &minutes(n)).text;
            assert_eq!(said, want, "{tag} {n}");
        }
    }
}

#[test]
fn the_rules_label_reads_in_each_language() {
    let words = ["Terms of use", "Conditions d’utilisation", "شروط الاستخدام"];
    for (tag, want) in TAGS.into_iter().zip(words) {
        let label = lang(tag).text(&format!("{VOICE_CARD}{CARD_RULE}"));
        assert_eq!(label, want, "{tag}");
    }
}

/// Light and heavy use by the hour [E1], in hundredths, and their words: Arabic's dollars agree with their number.
const PRICES: [(u32, [&str; 3]); 2] = [
    (300, ["$3", "3\u{a0}$", "3 دولارات"]),
    (1200, ["$12", "12\u{a0}$", "12 دولارًا"]),
];

/// The warning's sentence before the switch in each language, naming the profile menu, not the service's labels.
const WARNED: [&str; 3] = [
    "Trains its models on your voice by default. To stop it, turn off this switch in your profile menu: ",
    "Entraîne ses modèles sur votre voix par défaut. Pour arrêter cela, désactivez ce réglage dans le menu de votre profil\u{a0}: ",
    "تستخدم الخدمة صوتك لتدريب نماذجها افتراضيًا. لإيقاف ذلك، عطِّل هذا الخيار في قائمة ملفك الشخصي: ",
];

/// The shared training warning's sentence before the switch, naming no menu, as any row's card may carry it.
const SHARED: [&str; 3] = [
    "Trains its models on your voice by default. To stop it, turn off this switch: ",
    "Entraîne ses modèles sur votre voix par défaut. Pour arrêter cela, désactivez ce réglage\u{a0}: ",
    "تستخدم الخدمة صوتك لتدريب نماذجها افتراضيًا. لإيقاف ذلك، عطِّل هذا الخيار: ",
];

/// The short mark a row shows for a training warning, `ElevenLabs`' own too.
const MARKS: [&str; 3] = [
    "Trains by default",
    "Entraînement activé",
    "التدريب مفعّل افتراضيًا",
];

#[test]
fn the_shared_training_warning_names_no_menu_in_each_language() {
    let switch = FactArg {
        name: "switch".to_owned(),
        value: FactValue::Text("Data use".to_owned()),
    };
    let fact = Fact {
        id: "trains".to_owned(),
        args: vec![switch],
        warn: true,
    };
    for (tag, want) in TAGS.into_iter().zip(SHARED) {
        let said = lang(tag).voice_fact(FACT_WARN, &fact).text;
        assert_eq!(said, format!("{want}Data use"), "{tag}");
    }
}

/// `ElevenLabs`' own warning, as its row gives it.
fn own_warning() -> Fact {
    let row = table().expect("the services table").get("elevenlabs");
    row.and_then(|r| r.facts.warn.clone()).expect("a warning")
}

#[test]
fn its_mark_and_first_sentence_are_the_shared_ones_written_once_in_each_language() {
    let id = own_warning().id;
    for (tag, (shared, own)) in TAGS.into_iter().zip(SHARED.into_iter().zip(WARNED)) {
        let (t, l) = (lang(tag), find(tag).expect("a shipped language"));
        let mark = t.text(&warn_mark_key("trains"));
        assert_eq!(t.text(&warn_mark_key(&id)), mark, "{tag}: one mark");
        let first = shared.split_inclusive(". ").next().expect("a sentence");
        assert!(own.starts_with(first), "{tag}: one first sentence");
        let files = l.files().collect::<String>();
        for once in [mark.as_str(), first.trim_end()] {
            assert_eq!(files.matches(once).count(), 1, "{tag}: {once}");
        }
    }
}

#[test]
fn its_warning_names_the_profile_menu_in_each_language_and_its_own_labels_apart() {
    let fact = own_warning();
    assert_ne!(fact.id, "trains", "its own id, not the shared warning");
    let Some(FactValue::Text(switch)) = fact.args.first().map(|a| a.value.clone()) else {
        panic!("its switch's labels")
    };
    for ((tag, want), mark) in TAGS.into_iter().zip(WARNED).zip(MARKS) {
        let t = lang(tag);
        assert_eq!(t.text(&warn_mark_key(&fact.id)), mark, "{tag}: its mark");
        let said = t.voice_fact(FACT_WARN, &fact);
        assert_eq!(said.text, format!("{want}{switch}"), "{tag}");
        let last = said.parts.last().map(|p| (p.text.as_str(), p.own));
        assert_eq!(
            last,
            Some((switch.as_str(), true)),
            "{tag}: its own labels apart"
        );
    }
}

#[test]
fn its_light_and_heavy_prices_read_in_each_language() {
    for (h, words) in PRICES {
        let price = FactArg {
            name: "price".to_owned(),
            value: FactValue::Money {
                amount: Hundredths(h),
                currency: "USD".to_owned(),
            },
        };
        let fact = Fact {
            id: "plain".to_owned(),
            args: vec![price],
            warn: false,
        };
        for (tag, want) in TAGS.into_iter().zip(words) {
            assert_eq!(
                lang(tag).voice_fact(FACT_PRICE, &fact).text,
                want,
                "{tag} {h}"
            );
        }
    }
}
