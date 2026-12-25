//! Texts built from parts: notices with their arguments, joined lists, hidden marks and the space bar.

use crate::{CONTROLS, all, items, lang};
use kx_module_api::keys::{
    ALL_KEYS, HIDDEN_RUN, MODULE_FAILED, NEWS_NEWER, SETTINGS_RESET, SETTINGS_UNSAVED,
    SIMPLE_INSTALLED, SIMPLE_PORTABLE, TRANSLATE_ASK, TRANSLATE_FAILED, WORDS_MISSING,
};
use kx_module_api::{ModuleId, Notice, NoticeArg, NoticeAsk, args};
use kx_ui::i18n::keys::{BADGE_JOIN, LIST_JOIN};

/// Line breaks a quoted TOML key may hold: LF, CR, NEL, and the line and paragraph separators.
const BREAKS: [char; 5] = ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'];
/// A C0 control character (BEL).
const C0: char = '\u{7}';
/// A translate site's name, as the selection module's site table gives it.
const SITE: &str = "Google Translate";
/// A newer version, as the new-version look names it.
const VERSION: &str = "1.2.0";

/// A notice `key` with every argument a notice may carry.
fn sample(key: &'static str) -> Notice {
    let mut notice = Notice::about(key, ModuleId::new("keyboard"));
    notice.args.extend([
        (args::KEYS, NoticeArg::List(items(&["size", "x"]))),
        (args::MORE, NoticeArg::Count(3)),
        (args::LANG, NoticeArg::Text("fr".into())),
        (args::APP, NoticeArg::Text("Claude".into())),
        (args::SITE, NoticeArg::Text(SITE.into())),
        (args::VERSION, NoticeArg::Text(VERSION.into())),
    ]);
    notice
}

#[test]
fn a_notice_shows_its_module_list_and_count() {
    let text = lang("en").notice(&sample(SETTINGS_RESET));
    let want = "Some Keyboard settings were not valid, so they went back to their defaults: size, x and 3 more.";
    assert_eq!(text, want);
}

#[test]
fn a_missing_word_list_is_told_by_the_language_name_the_notice_carries() {
    let mut notice = sample(WORDS_MISSING);
    notice.args[3].1 = NoticeArg::Text("\u{2067}français\u{2069}".into());
    let en =
        "The word list for français is missing, so suggestions come only from the words you type.";
    assert_eq!(lang("en").notice(&notice), en);
    notice.args[3].1 = NoticeArg::Text("العربية".into());
    let ar = "قائمة كلمات العربية غير موجودة، لذا تأتي الاقتراحات من الكلمات التي تكتبها فقط.";
    assert_eq!(lang("ar").notice(&notice), ar);
}

#[test]
fn a_hidden_run_names_the_app_it_was_started_from() {
    let notice = sample(HIDDEN_RUN);
    let en = "KeyXtend was started from inside Claude, where Windows hides what KeyXtend saves, so nothing is saved \
              this time. Quit KeyXtend, then start it from the Start menu.";
    assert_eq!(lang("en").notice(&notice), en);
    let fr = "KeyXtend a été lancé depuis Claude, où Windows cache ce que KeyXtend enregistre\u{a0}: rien n’est donc \
              enregistré cette fois. Quittez KeyXtend, puis relancez-le depuis le menu Démarrer.";
    assert_eq!(lang("fr").notice(&notice), fr);
    let ar = "شُغِّل KeyXtend من داخل Claude، حيث يُخفي Windows ما يحفظه KeyXtend، لذا لن يُحفَظ أي شيء هذه المرة. \
              أنهِ KeyXtend، ثم شغّله من قائمة ابدأ.";
    assert_eq!(lang("ar").notice(&notice), ar);
}

/// Each note of the simple way and its buttons in `tag`'s words: installed, portable, Got it, Don't show again.
fn simple_way(tag: &str) -> [String; 4] {
    let t = lang(tag);
    let [installed, portable] = [SIMPLE_INSTALLED, SIMPLE_PORTABLE].map(|k| t.notice(&sample(k)));
    let ask = NoticeAsk::GOT_IT_NO_MORE;
    [installed, portable, t.text(ask.yes), t.text(ask.no)]
}

#[test]
fn the_simple_way_says_what_it_lacks_and_names_the_installers_choice_in_its_words() {
    let en = [
        "KeyXtend runs the simple way, so it stays below the Start menu and cannot type into apps run as \
         administrator. To change this, run the installer again and choose \"Yes, full powers\".",
        "The portable KeyXtend stays below the Start menu and cannot type into apps run as administrator. To change \
         this, install KeyXtend and choose \"Yes, full powers\".",
        "Got it",
        "Don't show again",
    ];
    assert_eq!(simple_way("en"), en);
    let fr = [
        "KeyXtend fonctionne de la manière simple\u{a0}: il reste sous le menu Démarrer et ne peut rien saisir dans \
         les applications lancées en tant qu’administrateur. Pour changer cela, relancez l’installation et \
         choisissez «\u{a0}Oui, les pleins pouvoirs\u{a0}».",
        "La version portable de KeyXtend reste sous le menu Démarrer et ne peut rien saisir dans les applications \
         lancées en tant qu’administrateur. Pour changer cela, installez KeyXtend et choisissez «\u{a0}Oui, les \
         pleins pouvoirs\u{a0}».",
        "J’ai compris",
        "Ne plus afficher",
    ];
    assert_eq!(simple_way("fr"), fr);
    let ar = [
        "يعمل KeyXtend بالطريقة البسيطة، فيبقى تحت قائمة ابدأ ولا يستطيع الكتابة في التطبيقات التي تعمل كمسؤول. \
         لتغيير ذلك، شغّل برنامج التثبيت مرة أخرى واختر «نعم، صلاحيات كاملة».",
        "تبقى نسخة KeyXtend المحمولة تحت قائمة ابدأ ولا تستطيع الكتابة في التطبيقات التي تعمل كمسؤول. لتغيير ذلك، \
         ثبّت KeyXtend واختر «نعم، صلاحيات كاملة».",
        "فهمت",
        "عدم الإظهار مجددًا",
    ];
    assert_eq!(simple_way("ar"), ar);
}

#[test]
fn translate_asks_by_the_sites_name_and_says_when_its_page_did_not_open() {
    let ask = sample(TRANSLATE_ASK);
    let en = "Translate opens Google Translate in your browser and sends it the text you selected.";
    assert_eq!(lang("en").notice(&ask), en);
    let fr =
        "Traduire ouvre Google Translate dans votre navigateur et lui envoie le texte sélectionné.";
    assert_eq!(lang("fr").notice(&ask), fr);
    let ar = "زر الترجمة يفتح Google Translate في متصفحك ويرسل إليه النص الذي حددته.";
    assert_eq!(lang("ar").notice(&ask), ar);
    let failed = sample(TRANSLATE_FAILED);
    let texts = ["en", "fr", "ar"].map(|tag| lang(tag).notice(&failed));
    let want = [
        "The translate page did not open.",
        "La page de traduction ne s’est pas ouverte.",
        "لم تُفتح صفحة الترجمة.",
    ];
    assert_eq!(texts, want);
}

#[test]
fn a_reset_that_names_no_setting_says_how_many() {
    let mut notice = sample(SETTINGS_RESET);
    notice.args[1].1 = NoticeArg::List(Vec::new());
    let text = lang("en").notice(&notice);
    let want =
        "Some Keyboard settings were not valid, so they went back to their defaults: 3 settings.";
    assert_eq!(text, want);
}

#[test]
fn french_names_the_part_in_guillemets() {
    let fr = lang("fr");
    let text = fr.notice(&sample(MODULE_FAILED));
    let want = "La partie «\u{a0}Clavier\u{a0}» s’est arrêtée après une erreur. Tout le reste fonctionne toujours.";
    assert_eq!(text, want);
    let unsaved = fr.notice(&sample(SETTINGS_UNSAVED));
    assert!(unsaved.contains("ne dureront que jusqu’à"), "{unsaved}");
}

#[test]
fn a_notice_about_an_unknown_module_shows_its_id() {
    let mut notice = sample(MODULE_FAILED);
    notice.args[0].1 = NoticeArg::Text("mystery".into());
    assert!(lang("fr").notice(&notice).contains("mystery"));
}

#[test]
fn every_notice_formats_with_its_arguments_in_every_language() {
    for t in all() {
        for key in ALL_KEYS {
            let text = t.notice(&sample(key));
            let tag = t.lang().tag;
            assert!(!text.contains(['{', '}']) && text != key, "{tag}: {text}");
        }
    }
}

#[test]
fn a_newer_version_is_named_by_the_app_and_its_numbers() {
    let notice = sample(NEWS_NEWER);
    let en = "KeyXtend 1.2.0 is out. You can get it from its download page.";
    let fr = "KeyXtend 1.2.0 est disponible. Vous le trouverez sur sa page de téléchargement.";
    let ar = "صدر KeyXtend 1.2.0. يمكنك الحصول عليه من صفحة التنزيل.";
    for (tag, want) in [("en", en), ("fr", fr), ("ar", ar)] {
        assert_eq!(lang(tag).notice(&notice), want);
    }
}

#[test]
fn each_language_joins_a_list_its_own_way() {
    let three = items(&["a", "b", "c"]);
    assert_eq!(lang("en").list(&three, 0), "a, b, c");
    assert_eq!(lang("fr").list(&three, 0), "a, b, c");
    // A Latin name after the Arabic "و" keeps its place in the Arabic order; after "،" it would not (ADR-0053).
    assert_eq!(lang("ar").list(&three, 0), "a وb وc");
}

#[test]
fn arabic_attaches_wa_to_each_setting_name_and_to_the_count() {
    let ar = lang("ar");
    let names = items(&["bubble_corner", "erase_gap_ms"]);
    assert_eq!(
        ar.text(LIST_JOIN),
        " \u{648}",
        "a space, then و joined to the next word"
    );
    assert_eq!(ar.list(&names, 0), "bubble_corner وerase_gap_ms");
    assert_eq!(
        ar.list(&names, 3),
        "bubble_corner وerase_gap_ms و3 إعدادات أخرى"
    );
}

#[test]
fn the_badge_joins_its_parts_with_each_languages_comma() {
    assert_eq!(lang("en").text(BADGE_JOIN), ", ");
    assert_eq!(lang("fr").text(BADGE_JOIN), ", ");
    // Its parts are Arabic words, so they take the Arabic comma, never a detached "و".
    assert_eq!(lang("ar").text(BADGE_JOIN), "\u{60c} ");
}

#[test]
fn latin_words_sit_in_arabic_text_without_marks() {
    let mut notice = sample(SETTINGS_RESET);
    notice.args.truncate(2);
    notice.args[1].1 = NoticeArg::List(items(&["log_level"]));
    let text = lang("ar").notice(&notice);
    assert!(text.ends_with("الافتراضية: log_level."), "{text:?}");
}

#[test]
fn bidi_controls_in_names_and_words_are_dropped() {
    let all_controls: String = CONTROLS.iter().collect();
    for t in all() {
        assert_eq!(t.list(&[format!("a{all_controls}b")], 0), "ab");
    }
    let only_controls = lang("en").list(std::slice::from_ref(&all_controls), 0);
    assert_eq!(only_controls, "1 setting", "counted, not named");
    let mut notice = sample(SETTINGS_RESET);
    notice.args[0].1 = NoticeArg::Text(format!("{all_controls}mystery"));
    notice.args[1].1 = NoticeArg::List(vec![format!("\u{202e}{all_controls}evil")]);
    let text = lang("ar").notice(&notice);
    assert!(!text.chars().any(|c| CONTROLS.contains(&c)), "{text:?}");
}

#[test]
fn line_breaks_and_control_characters_in_names_are_dropped() {
    let names: Vec<String> = BREAKS.iter().map(|b| format!("a{b}b")).collect();
    let names = [names, vec![format!("c{C0}d")]].concat();
    let mut notice = sample(SETTINGS_RESET);
    notice.args[1].1 = NoticeArg::List(names.clone());
    for t in all() {
        let tag = t.lang().tag;
        let want = ["ab", "ab", "ab", "ab", "ab", "cd"].join(&t.text(LIST_JOIN));
        assert_eq!(t.list(&names, 0), want, "{tag}");
        let text = t.notice(&notice);
        let bad = text.chars().find(|c| c.is_control() || BREAKS.contains(c));
        assert_eq!(bad, None, "{tag}: {text:?}");
        assert!(text.contains(&want), "{tag}: {text:?}");
    }
}

#[test]
fn the_space_bar_joins_the_language_and_the_layout() {
    let en = lang("en");
    assert_eq!(en.space(&items(&["English", "US"])), "English · US");
    assert_eq!(en.space(&items(&["English"])), "English");
    assert_eq!(en.space(&[]), "");
}

#[test]
fn os_names_on_the_space_bar_lose_their_hidden_marks() {
    let all_controls: String = CONTROLS.iter().collect();
    let parts = [
        format!("{all_controls}English"),
        format!("U{}S{C0}", BREAKS[0]),
    ];
    for t in all() {
        let want = t.space(&items(&["English", "US"]));
        assert_eq!(t.space(&parts), want, "{}", t.lang().tag);
    }
}

#[test]
fn a_space_bar_part_of_hidden_marks_only_is_left_out() {
    let en = lang("en");
    let hidden: String = CONTROLS.iter().chain(&BREAKS).collect();
    assert_eq!(en.space(&[hidden.clone(), "US".to_owned()]), "US");
    assert_eq!(en.space(&["English".to_owned(), hidden.clone()]), "English");
    assert_eq!(en.space(&[hidden]), "");
}
