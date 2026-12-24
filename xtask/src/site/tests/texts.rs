//! Texts that stop a build: missing, unused, or with other facts than in another language.

use super::{Kit, page};

#[test]
fn a_text_missing_in_one_language_is_refused() {
    let kit = page("<p>{{ more }}</p>");
    for (lang, more) in [("en", "More"), ("ar", "المزيد")] {
        let file = format!("site/text/{lang}.ftl");
        let body = std::fs::read_to_string(kit.path(&file)).unwrap();
        kit.put(&file, format!("{body}more = {more}\n"));
    }
    kit.refused("text/fr.ftl", "more is missing");
}

#[test]
fn a_text_used_nowhere_is_refused() {
    let kit = Kit::new();
    kit.text("more = More\n", "");
    kit.refused("text/en.ftl, line 4", "more is used nowhere");
}

#[test]
fn a_text_another_one_names_counts_as_used() {
    let kit = Kit::new();
    kit.text("-app = K\nmore = { -app }\n", "<p>{{ more }}</p>");
    assert!(kit.make().unwrap().contains("<p>K</p>"));
}

#[test]
fn a_fact_in_one_language_only_is_refused() {
    let kit = Kit::new();
    kit.text("more = { $version }\n", "<p>{{ more }}</p>");
    let file = "site/text/fr.ftl";
    let body = std::fs::read_to_string(kit.path(file)).unwrap();
    kit.put(file, body.replace("{ $version }", "1.2.3"));
    kit.refused("text/fr.ftl, line 4", "more lacks { $version }");
}

#[test]
fn an_unknown_fact_setting_or_text_is_refused() {
    let kit = Kit::new();
    kit.text("more = { $wrong }\n", "<p>{{ more }}</p>");
    let faults = kit.make().unwrap_err();
    assert!(
        faults[0].contains("text/en.ftl, line 4: more: no fact is named wrong"),
        "{faults:?}"
    );
    for body in [
        "<p>{{ $wrong }}</p>",
        "<p>{{ $set-demo-wrong }}</p>",
        "<p>{{ wrong }}</p>",
    ] {
        page(body).refused("pages/10-one.html, line 5", "is named");
    }
}

#[test]
fn a_text_file_that_does_not_read_is_refused() {
    let kit = Kit::new();
    let body = std::fs::read_to_string(kit.path("site/text/fr.ftl")).unwrap();
    kit.put("site/text/fr.ftl", format!("{body}title = Again\n"));
    kit.refused("text/fr.ftl, line 4", "title is written twice");
    kit.put("site/text/fr.ftl", format!("{body}not a text\n"));
    let faults = kit.make().unwrap_err();
    assert!(
        faults[0].starts_with("site/text/fr.ftl, line 4: "),
        "{faults:?}"
    );
    kit.cut("site/text/fr.ftl");
    let faults = kit.make().unwrap_err();
    assert_eq!(faults[0], "site/text/fr.ftl: is missing");
}

#[test]
fn an_escape_cut_short_before_a_letter_is_refused_by_its_file_and_line() {
    let kit = Kit::new();
    kit.text(
        "group =\n    .more = {\"\\u41é\"}\n",
        "<p>{{ group.more }}</p>",
    );
    let why = "this does not read as Fluent: \\u needs 4";
    kit.refused("text/", &format!("line 5: {why}"));
    let kit = Kit::new();
    kit.words("key =\n    .rclick = {\"\\U1F60ض\"}\n");
    let faults = kit.make().unwrap_err();
    let want = "words/en.ftl, line 7: this does not read as Fluent: \\U needs 6";
    assert!(faults.iter().any(|f| f.starts_with(want)), "{faults:?}");
}

#[test]
fn a_blank_text_is_refused() {
    let kit = Kit::new();
    kit.text("more = {\" \"}\n", "<p>{{ more }}</p>");
    let faults = kit.make().unwrap_err();
    assert!(
        faults[0].contains("text/en.ftl, line 4: more says nothing"),
        "{faults:?}"
    );
}

#[test]
fn an_unknown_word_of_the_app_or_one_with_a_value_of_its_own_is_refused() {
    let kit = Kit::new();
    kit.words("key =\n    .rclick = Hold\n    .many = { $count } keys\nkey-rclick = Two\n");
    for (name, why) in [
        ("$app-key-none", "no text of the app is named key-none"),
        ("$app-key-many", "needs $count"),
        ("$app-key-rclick", "names two texts of the app"),
    ] {
        kit.text("", &format!("<p>{{{{ {name} }}}}</p>"));
        kit.refused("pages/10-one.html, line 5", why);
    }
}

#[test]
fn a_text_goes_on_over_several_lines_as_one() {
    let kit = Kit::new();
    kit.text(
        "more =\n    One\n    two\n",
        "<p title=\"{{ more }}\">{{ more }}</p>",
    );
    let file = "site/text/ar.ftl";
    let body = std::fs::read_to_string(kit.path(file)).unwrap();
    kit.put(file, body.replace("One", "واحد"));
    let made = kit.make().unwrap();
    assert!(made.contains("<p title=\"One two\">One two</p>"), "{made}");
}

#[test]
fn a_text_the_apps_own_reader_reads_otherwise_is_refused() {
    let choice = |arm: &str| format!("more = {{ $version ->\n    [{arm}] A\n   *[other] B\n }}\n");
    let kit = Kit::new();
    for (texts, why) in [
        (choice("one"), "plural word"),
        (choice("few"), "plural word"),
        (choice("2"), "by a number"),
        ("more = { 5 }\n".into(), "number"),
        ("more = { NUMBER($version) }\n".into(), "function"),
        ("more = One\n    * two\n".into(), ""),
        ("more = One\n    [two]\n".into(), ""),
        ("more = One\n\ttwo\n".into(), ""),
        ("more = One\n# note\n    two\n".into(), ""),
        ("-app = K\n    .long = K\nmore = { -app.long }\n".into(), ""),
        ("-app = K\nmore = { -app(case: \"a\") }\n".into(), "value"),
        (
            "-app = { $version }\nmore = { -app }\n".into(),
            "takes no fact",
        ),
        ("more = {\"\\u41\"}\n".into(), ""),
    ] {
        kit.text(&texts, "<p>{{ more }}</p>");
        kit.refused("text/", why);
    }
}

#[test]
fn a_plain_word_of_the_app_that_windows_never_shows_is_refused() {
    let kit = Kit::new();
    kit.words(
        "note =\n    .off = Off\n    .off-windows = Off here\n    .on = On\n    .on-macos = On there\n",
    );
    let shows = |name: &str| {
        let heading = format!("<h2>{{{{ $app-note-{name} }}}}</h2>");
        kit.text(
            "",
            &format!("<div id=\"{{{{ $lang }}}}-a\">{heading}</div>"),
        );
    };
    shows("off");
    let at = "pages/10-one.html, line 5";
    kit.refused(at, "the app's note.off is note.off-windows on Windows");
    for (name, words) in [("off-windows", "Off here"), ("on", "On")] {
        shows(name);
        kit.put("site/ways.toml", format!("note-{name} = \"a\"\n"));
        let made = kit.make().unwrap();
        assert!(made.contains(&format!("<h2>{words}</h2>")), "{made}");
    }
}
