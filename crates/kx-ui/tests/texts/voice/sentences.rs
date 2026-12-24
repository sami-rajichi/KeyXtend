//! The sentences that say when the voice leaves this PC, word for word in each language: the Cloud page's line, a card's
//! question, the bar's line and Compare's warning, whose names end with "and"; and the bar's for the model on this PC.
//! A dictation also ends by itself, at the longest time or after a silence, so none of them may say "Stop" alone.

use crate::{items, lang};
use kx_ui::i18n::keys::vars::{NAME, NAMES};
use kx_ui::i18n::keys::{
    VOICE_CARD_ASK, VOICE_CARD_CUSTOM, VOICE_CLOUD_SUB, VOICE_ON_BAR_CLOUD, VOICE_ON_DEVICE,
    VOICE_SEND_WARNING,
};

/// The UI languages, in the order the tables give their words.
const TAGS: [&str; 3] = ["en", "fr", "ar"];

/// The line under the Cloud page's title.
const SUB: [&str; 3] = [
    "Your own key · no sound leaves before a dictation ends",
    "Votre propre clé · aucun son ne part avant la fin de la dictée",
    "بمفتاحك الخاص · لا يُرسَل أي صوت قبل انتهاء الإملاء",
];

/// What Confirm on Groq's card says yes to.
const ASK: [&str; 3] = [
    "Your voice goes to Groq when a dictation ends, with your own key, the language and the model’s name; \
     nothing goes while you speak. \
     A dictation ends at your click, at the longest time, or after a silence if you chose that.",
    "Votre voix part vers Groq à la fin de la dictée, avec votre propre clé, la langue et le nom du modèle\u{a0}; \
     rien ne part pendant que vous parlez. \
     La dictée se termine à votre clic, à sa durée maximale, ou après un silence si vous l’avez choisi.",
    "يُرسَل صوتك إلى Groq عند انتهاء الإملاء، مع مفتاحك الخاص واللغة واسم النموذج، ولا يُرسَل شيء وأنت تتكلم. \
     ينتهي الإملاء بنقرة منك، أو عند بلوغ أقصى مدة له، أو بعد صمت إذا اخترت ذلك.",
];

/// The bar's line while the address the user types takes the voice, named as the card and Compare name it.
const BAR: [&str; 3] = [
    "Your voice goes to the address you type when the dictation ends",
    "Votre voix partira vers l’adresse que vous saisissez à la fin de la dictée",
    "يُرسَل صوتك إلى العنوان الذي تكتبه عند انتهاء الإملاء",
];

/// Compare's warning for Groq and the typed address, then for Groq, `ElevenLabs` and the typed address; Arabic joins
/// و to the next word, as CLDR's "{0} و{1}" does.
const SEND: [[&str; 3]; 2] = [
    [
        "Compare sends your voice to Groq and the address you type when the recording ends.",
        "Comparer enverra votre voix à Groq et l’adresse que vous saisissez à la fin de l’enregistrement.",
        "سترسل المقارنة صوتك إلى Groq والعنوان الذي تكتبه عند انتهاء التسجيل.",
    ],
    [
        "Compare sends your voice to Groq, ElevenLabs and the address you type when the recording ends.",
        "Comparer enverra votre voix à Groq, ElevenLabs et l’adresse que vous saisissez à la fin de l’enregistrement.",
        "سترسل المقارنة صوتك إلى Groq وElevenLabs والعنوان الذي تكتبه عند انتهاء التسجيل.",
    ],
];

#[test]
fn the_cloud_page_and_a_card_say_when_the_voice_goes() {
    for (i, tag) in TAGS.iter().enumerate() {
        let t = lang(tag);
        assert_eq!(t.text(VOICE_CLOUD_SUB), SUB[i], "{tag}");
        let ask = t.voice_with(VOICE_CARD_ASK, &[(NAME, "Groq".to_owned())]);
        assert_eq!(ask, ASK[i], "{tag}");
    }
}

#[test]
fn the_bar_says_when_the_voice_goes_to_the_typed_address() {
    for (tag, bar) in TAGS.iter().zip(BAR) {
        let t = lang(tag);
        let custom = t.text(VOICE_CARD_CUSTOM);
        assert_eq!(
            t.voice_with(VOICE_ON_BAR_CLOUD, &[(NAME, custom)]),
            bar,
            "{tag}"
        );
    }
}

/// The bar's line while Whisper Turbo on this PC writes (owner, 2026-11-22).
const DEVICE: [&str; 3] = [
    "Whisper Turbo writes what you say",
    "Whisper Turbo transcrit ce que vous dites",
    "يكتب Whisper Turbo ما تقوله",
];

#[test]
fn the_bar_names_the_model_on_this_pc_in_the_approved_words() {
    for (tag, bar) in TAGS.iter().zip(DEVICE) {
        let t = lang(tag);
        let name = "Whisper Turbo".to_owned();
        assert_eq!(t.voice_with(VOICE_ON_DEVICE, &[(NAME, name)]), bar, "{tag}");
    }
}

#[test]
fn compares_warning_ends_its_names_with_and_in_each_language() {
    for (i, tag) in TAGS.iter().enumerate() {
        let t = lang(tag);
        let custom = t.text(VOICE_CARD_CUSTOM);
        for (names, send) in [&["Groq"][..], &["Groq", "ElevenLabs"]].iter().zip(SEND) {
            let mut names = items(names);
            names.push(custom.clone());
            let line = t.voice_with(VOICE_SEND_WARNING, &[(NAMES, t.and_list(&names))]);
            assert_eq!(line, send[i], "{tag}");
        }
    }
}

#[test]
fn a_list_of_one_is_that_name_and_of_none_is_empty() {
    for tag in TAGS {
        let t = lang(tag);
        assert_eq!(t.and_list(&items(&["Groq"])), "Groq", "{tag}");
        assert_eq!(t.and_list(&[]), "", "{tag}");
    }
}
