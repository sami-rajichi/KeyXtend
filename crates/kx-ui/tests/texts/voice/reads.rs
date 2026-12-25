//! Compare's set texts word for word in each language, each after its kind title, the first being the text Compare
//! read before there were several, the line that asks for a download first, and the Summary's words.

use crate::lang;
use kx_module_api::ports::PanelButton;
use kx_ui::i18n::keys::vars::{ALL, READ};
use kx_ui::i18n::keys::{
    VOICE_COL, VOICE_FETCH_FIRST, VOICE_READ_KIND, VOICE_READ_TEXT, VOICE_SUMMARY_NONE,
    VOICE_TEXTS_COL, VOICE_TEXTS_OF, VOICE_WORD, panel_button_id,
};

/// The UI languages, in the order the tables give their words.
const TAGS: [&str; 3] = ["en", "fr", "ar"];

/// Each language's set texts in the list's order, each after its kind title (Compare texts design, "The texts").
const READS: [[(&str, &str); 5]; 3] = [
    [
        (
            "Everyday",
            "The evening train leaves at a quarter past seven. Please bring a warm coat, two sandwiches and the blue umbrella, because the weather on the coast changes quickly.",
        ),
        (
            "Names and places",
            "Last spring, Amira and Julian drove from Edinburgh to Marseille, then took the ferry to Tunis to visit their friend Doctor Haddad.",
        ),
        (
            "Numbers",
            "Please book 2 rooms for 3 nights and add 1 extra bed. We arrive in the evening with 4 bags and 10 boxes.",
        ),
        (
            "A question",
            "Could you call me back tomorrow morning, before ten? If you cannot, send me a short message, and I will read it after lunch.",
        ),
        (
            "Technical words",
            "Open the settings, turn on Bluetooth, pair the wireless keyboard, and restart the laptop if the cursor freezes.",
        ),
    ],
    [
        (
            "Quotidien",
            "Le train du soir part à sept heures et quart. Prenez un manteau chaud, deux sandwichs et le parapluie bleu, car le temps change vite sur la côte.",
        ),
        (
            "Noms et lieux",
            "Au printemps dernier, Amira et Julien sont allés de Bordeaux à Marseille, puis ont pris le bateau pour Tunis afin de rendre visite au docteur Haddad.",
        ),
        (
            "Nombres",
            "Réservez 2 chambres pour 3 nuits et ajoutez 1 lit d’appoint. Nous arrivons le soir avec 4 valises et 10 cartons.",
        ),
        (
            "Une question",
            "Pourriez-vous me rappeler demain matin, avant dix heures\u{a0}? Sinon, envoyez-moi un court message, je le lirai après le déjeuner.",
        ),
        (
            "Mots techniques",
            "Ouvrez les paramètres, activez le Bluetooth, associez le clavier sans fil, puis redémarrez l’ordinateur portable si le curseur se fige.",
        ),
    ],
    [
        (
            "الحياة اليومية",
            "يغادر قطار المساء في السابعة والربع. يُرجى إحضار معطف دافئ وشطيرتين والمظلة الزرقاء، لأن الطقس على الساحل يتغير بسرعة.",
        ),
        (
            "أسماء وأماكن",
            "في الربيع الماضي، سافر يوسف وأميرة من صفاقس إلى الدار البيضاء، ثم ركبا الطائرة إلى القاهرة لزيارة الدكتور حداد.",
        ),
        (
            "أرقام",
            "احجز 3 غرف لمدة 5 ليالٍ، وأضف سريرًا إضافيًا واحدًا. سنصل مساءً مع 4 حقائب، ومعنا أيضًا 10 صناديق.",
        ),
        (
            "سؤال",
            "هل يمكنك أن تتصل بي غدًا صباحًا قبل الظهر؟ وإن لم تستطع، فأرسل لي رسالة قصيرة، وسأقرؤها بعد الغداء.",
        ),
        (
            "كلمات تقنية",
            "افتح الإعدادات، وشغّل البلوتوث، ثم اربط لوحة المفاتيح اللاسلكية، وأعد تشغيل الكمبيوتر المحمول إذا توقف المؤشر.",
        ),
    ],
];

/// The line on Compare's first page while a model on this PC waits for its download.
const NOTE: [&str; 3] = [
    "To compare a model on this PC, download it first on the Models page.",
    "Pour comparer un modèle sur ce PC, téléchargez-le d’abord sur la page Modèles.",
    "لمقارنة نموذج على هذا الكمبيوتر، نزِّله أولًا من صفحة النماذج.",
];

#[test]
fn each_language_lists_five_titled_texts_word_for_word() {
    for (tag, reads) in TAGS.iter().zip(READS) {
        let t = lang(tag);
        let got: Vec<(String, String)> = t
            .voice_reads()
            .into_iter()
            .map(|r| (r.kind, r.text))
            .collect();
        let want = reads.map(|(kind, text)| (kind.to_owned(), text.to_owned()));
        assert_eq!(got, want, "{tag}");
        assert_eq!(
            got[0],
            (t.text(VOICE_READ_KIND), t.text(VOICE_READ_TEXT)),
            "{tag}: the first"
        );
    }
}

#[test]
fn the_download_line_reads_as_approved() {
    for (tag, note) in TAGS.iter().zip(NOTE) {
        assert_eq!(lang(tag).text(VOICE_FETCH_FIRST), note, "{tag}");
    }
}

/// The Summary's words: its button and title, its column of texts read, 3 texts read of 5, and its line with none read.
const SUMMARY: [[&str; 4]; 3] = [
    [
        "Summary",
        "Texts read",
        "3 of 5",
        "No text read in this language yet.",
    ],
    [
        "Résumé",
        "Textes lus",
        "3 sur 5",
        "Aucun texte lu dans cette langue pour l’instant.",
    ],
    [
        "الملخّص",
        "النصوص المقروءة",
        "3 من 5",
        "لم يُقرأ أي نص بهذه اللغة بعد.",
    ],
];

#[test]
fn the_summarys_words_read_as_approved() {
    for (tag, words) in TAGS.iter().zip(SUMMARY) {
        let t = lang(tag);
        let read = [(READ, "3".to_owned()), (ALL, "5".to_owned())];
        let got = [
            t.text(&format!(
                "{VOICE_WORD}{}",
                panel_button_id(PanelButton::Summary)
            )),
            t.text(&format!("{VOICE_COL}{VOICE_TEXTS_COL}")),
            t.voice_with(VOICE_TEXTS_OF, &read),
            t.text(VOICE_SUMMARY_NONE),
        ];
        assert_eq!(got, words, "{tag}");
    }
}
