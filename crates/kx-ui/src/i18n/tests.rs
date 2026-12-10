//! The language choice, the dot rule, the fallback and missing keys, on small test files.

use super::*;

/// A small English file: a plain message, a group and a text with an argument.
static EN: Lang = Lang {
    tag: "en",
    rtl: false,
    ftl: "plain = Plain\ngroup =\n    .name = Named\n    .only-en = English only\nhello = Hello { $who }\n",
    extra: &[PART],
};

/// A small French file that lacks `group.only-en` and has a broken line before its last entry.
static FR: Lang = Lang {
    tag: "fr",
    rtl: false,
    ftl: "plain = Simple\ngroup =\n    .name = Nommé\nbroken line\nafter = Après\n",
    extra: &[],
};

/// A feature file of `EN`: a key of its own, and `plain` again, which the main file's text keeps.
const PART: &str = "part =\n    .own = Its own\nplain = Again\n";

/// The system language of this PC, which only the tray speaks.
const OS: &str = "fr-FR";

/// The host the plain tests read for; the per-host tests read for each.
const HOST: HostOs = HostOs::Windows;

/// A file with per-host texts: Alt with macOS's own name, and the system key with Windows' and Linux's names alone.
static HOSTED: Lang = Lang {
    tag: "en",
    rtl: false,
    ftl: "key =\n    .alt = Alt\n    .alt-macos = Option\n    .win-windows = Windows key\n    .win-linux = Super key\nwin-macos = A message\n",
    extra: &[],
};

/// A file with a table label and its macOS text, which the label list reads through the per-host lookup.
static LABELS: Lang = Lang {
    tag: "en",
    rtl: false,
    ftl: "fill =\n    .label-email = Email\n    .label-email-macos = Mail\n",
    extra: &[],
};

#[test]
fn auto_follows_the_layouts_language() {
    assert_eq!(pick(AUTO, "en").tag, "en");
    assert_eq!(pick(AUTO, "ar").tag, "ar");
    assert_eq!(pick(AUTO, "fr").tag, "fr");
}

#[test]
fn a_layout_language_without_texts_gives_english() {
    for layout in ["de", "zh-Hant-TW", "not a tag"] {
        assert_eq!(pick(AUTO, layout).tag, "en", "{layout:?}");
    }
}

#[test]
fn with_no_layout_language_the_keyboard_speaks_english() {
    assert_eq!(pick(AUTO, "").tag, "en");
}

#[test]
fn odd_but_real_tags_are_read() {
    assert_eq!(pick(AUTO, "fr_CA").tag, "fr");
    assert_eq!(pick(AUTO, "AR-tn").tag, "ar");
    assert_eq!(os_lang("fr-FR-u-ca-gregory").tag, "fr");
}

#[test]
fn a_supported_setting_pins_the_keyboards_language() {
    assert_eq!(pick("ar", "fr").tag, "ar");
    assert_eq!(pick("fr", "en").tag, "fr");
    assert_eq!(pick("fr", "").tag, "fr");
}

#[test]
fn an_unknown_setting_follows_the_layout() {
    assert_eq!(pick("xx", "ar").tag, "ar");
    assert_eq!(pick("", "en").tag, "en");
}

#[test]
fn the_system_language_ignores_the_layout_and_falls_back_to_english() {
    assert_eq!(os_lang("ar-TN").tag, "ar");
    assert_eq!(os_lang(OS).tag, "fr");
    assert_eq!(os_lang("de-DE").tag, "en");
}

#[test]
fn the_table_starts_with_english_and_marks_arabic_right_to_left() {
    let tags: Vec<&str> = LANGS.iter().map(|l| l.tag).collect();
    assert_eq!(tags, ["en", "fr", "ar"]);
    assert!(LANGS.iter().all(|l| l.rtl == (l.tag == "ar")));
    assert_eq!(find("fr").map(|l| l.tag), Some("fr"));
    assert!(find(AUTO).is_none());
}

#[test]
fn a_dotted_key_is_an_attribute_and_a_plain_key_a_message() {
    let t = I18n::of(&EN, &EN, HOST);
    assert_eq!(t.text("plain"), "Plain");
    assert_eq!(t.text("group.name"), "Named");
}

#[test]
fn a_group_without_its_own_text_shows_its_key() {
    let t = I18n::of(&EN, &EN, HOST);
    assert_eq!(t.text("group"), "group");
    assert_eq!(t.text("group.nothing"), "group.nothing");
    assert_eq!(t.text("group.name.deeper"), "group.name.deeper");
}

#[test]
fn a_key_the_language_lacks_comes_from_english() {
    let t = I18n::of(&FR, &EN, HOST);
    assert_eq!(t.text("group.name"), "Nommé");
    assert_eq!(t.text("group.only-en"), "English only");
    assert!(t.has("group.name") && !t.has("group.only-en"));
    assert_eq!(t.lang().tag, "fr");
}

#[test]
fn a_key_missing_everywhere_shows_itself_and_a_name_its_id() {
    let t = I18n::of(&FR, &EN, HOST);
    assert_eq!(t.text("nowhere.at-all"), "nowhere.at-all");
    assert_eq!(t.name_of("module", "mystery"), "mystery");
    assert_eq!(t.name_of("group", "name"), "Nommé");
}

#[test]
fn a_broken_line_leaves_the_other_texts() {
    let t = I18n::of(&FR, &EN, HOST);
    assert_eq!(t.text("after"), "Après");
    assert_eq!(t.text("plain"), "Simple");
}

#[test]
fn a_missing_argument_never_panics() {
    let t = I18n::of(&EN, &EN, HOST);
    assert!(t.text("hello").starts_with("Hello"));
}

#[test]
fn texts_can_move_between_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<I18n>();
}

#[test]
fn a_feature_file_shares_the_texts_and_never_overrides_the_main_file() {
    let t = I18n::of(&EN, &EN, HOST);
    assert_eq!(t.text("part.own"), "Its own");
    assert!(t.has("part.own"));
    assert_eq!(t.text("plain"), "Plain", "the main file's text");
    let files: Vec<&str> = EN.files().collect();
    assert_eq!(files, [EN.ftl, PART]);
    assert_eq!(FR.files().count(), 1);
}

#[test]
fn a_hosts_own_text_comes_before_the_plain_one() {
    let on = |host| I18n::of(&HOSTED, &HOSTED, host);
    assert_eq!(on(HostOs::MacOs).text("key.alt"), "Option");
    assert_eq!(
        on(HostOs::Windows).text("key.alt"),
        "Alt",
        "the plain text behind it"
    );
    assert_eq!(on(HostOs::Linux).text("key.win"), "Super key");
    assert_eq!(on(HostOs::Windows).text("key.win"), "Windows key");
    let mac = on(HostOs::MacOs);
    assert_eq!(
        mac.text("key.win"),
        "key.win",
        "no text on a host without one"
    );
    assert!(!mac.has("key.win") && on(HostOs::Linux).has("key.win"));
    assert_eq!(
        mac.text("key.win-windows"),
        "Windows key",
        "a per-host key by its own name"
    );
    assert_eq!(mac.host(), HostOs::MacOs);
}

#[test]
fn a_message_without_a_dot_has_no_per_host_text() {
    let mac = I18n::of(&HOSTED, &HOSTED, HostOs::MacOs);
    assert_eq!(mac.text("win"), "win");
    assert_eq!(mac.text("win-macos"), "A message");
}

#[test]
fn the_label_list_reads_a_hosts_own_label_under_its_plain_id() {
    let on = |host| I18n::of(&LABELS, &LABELS, host).fill_labels();
    let mac: Vec<(String, String)> = on(HostOs::MacOs).into_iter().collect();
    assert_eq!(mac, [("email".to_owned(), "Mail".to_owned())]);
    assert_eq!(on(HostOs::Windows)["email"], "Email");
}
