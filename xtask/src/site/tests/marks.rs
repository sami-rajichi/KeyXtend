//! Marks inside a sentence: bold words, a key and a link, the same ones in every language, in any order.

use super::{Kit, page};

const AT: &str = "pages/10-one.html, line 5";
/// A sentence with every mark.
const SENTENCE: &str =
    "more = Press <key>Shift</key>, <b>then</b> read <a name=\"help\">the <help></a>.\n";
/// An element that gives its link's address.
const PLACE: &str = "<p link-help=\"{{ $repository }}/help?a=1&b=2\">{{ more }}</p>";

/// A site with the text `more` as `texts` has it, whose page holds `body`.
fn site(texts: &str, body: &str) -> Kit {
    let kit = Kit::new();
    kit.text(texts, body);
    kit
}

#[test]
fn a_sentence_holds_bold_words_a_key_and_a_link() {
    let sentence = SENTENCE.replace("<help>", "{\"<help>\"}");
    let made = site(&sentence, PLACE).make().unwrap();
    let want = "<p>Press <kbd>Shift</kbd>, <strong>then</strong> read \
                <a href=\"https://example.com/demo/help?a=1&amp;b=2\">the &lt;help&gt;</a>.</p>";
    assert!(made.contains(want), "{made}");
    assert!(!made.contains("link-help"), "{made}");
}

#[test]
fn a_link_may_lead_to_a_place_in_its_own_language() {
    let kit = site(
        "more = See <a name=\"top\">the top</a>\n",
        "<div link-top=\"#{{ $lang }}\"><p>{{ more }}</p></div>",
    );
    let made = kit.make().unwrap();
    assert!(
        made.contains("See <a class=\"way\" href=\"#en\">the top</a>"),
        "{made}"
    );
    assert!(
        made.contains("See <a class=\"way\" href=\"#ar\">the top</a>"),
        "{made}"
    );
}

#[test]
fn each_language_has_the_same_marks_in_any_order() {
    let kit = site("more = <b>One</b> <key>Two</key>\n", "<p>{{ more }}</p>");
    let file = "site/text/fr.ftl";
    let french = std::fs::read_to_string(kit.path(file)).unwrap();
    let marked = "<b>One</b> <key>Two</key>";
    kit.put(file, french.replace(marked, "<key>Deux</key> <b>Un</b>"));
    assert!(kit.make().is_ok(), "{:?}", kit.make());
    for other in ["<b>Un</b> Deux", "<b>Un</b> <b>Deux</b>", "Un Deux"] {
        kit.put(file, french.replace(marked, other));
        kit.refused("text/fr.ftl, line 4", "more has other marks");
    }
    let link = "more = <a name=\"help\">One</a>\n";
    let kit = site(link, PLACE);
    let french = std::fs::read_to_string(kit.path(file)).unwrap();
    kit.put(file, french.replace("\"help\"", "\"aide\""));
    kit.tells("text/fr.ftl, line 4", "more has other marks");
}

#[test]
fn a_mark_that_nests_or_never_ends_is_refused() {
    for (words, why) in [
        ("<b>a <key>b</key></b>", "inside another"),
        ("<b>a", "never closed"),
        ("a</b>", "ends no mark"),
        ("<i>a</i>", "may not stand in a text"),
        ("<b onclick=\"a()\">a</b>", "may not stand in a text"),
        (
            "<a href=\"https://example.com\">a</a>",
            "may not stand in a text",
        ),
    ] {
        let kit = site(&format!("more = {words}\n"), "<p>{{ more }}</p>");
        kit.refused("text/", why);
    }
    let kit = site(
        "bold = <b>a</b>\nmore = <key>{ bold }</key>\n",
        "<p>{{ more }}</p>",
    );
    kit.refused("text/", "inside another");
}

#[test]
fn a_marked_text_stands_only_between_two_tags() {
    let marked = "more = a <b>b</b>\n";
    for body in [
        "<p title=\"{{ more }}\">{{ title }}</p>",
        "<script type=\"application/json\">[{{ more }}]</script>",
    ] {
        site(marked, body).refused(AT, "more has a mark");
    }
    site(marked, "<svg><title>{{ more }}</title></svg>").refused(AT, "a title does not take");
}

#[test]
fn a_links_name_and_its_address_need_each_other() {
    let link = "more = <a name=\"help\">a</a>\n";
    site(link, "<p>{{ more }}</p>").refused(AT, "link-help=");
    page("<p link-help=\"#en\">{{ title }}</p>").refused(AT, "no text here has the mark");
    site(
        link,
        "<p link-help=\"https://elsewhere.example.org\">{{ more }}</p>",
    )
    .tells(AT, "off the site's list");
    site(link, "<p link-help=\"#none\">{{ more }}</p>").refused(AT, "no element has the id none");
    site(link, "<a href=\"#en\" link-help=\"#en\">{{ more }}</a>").refused(AT, "inside another");
}

#[test]
fn personal_data_split_by_a_mark_is_refused() {
    let kit = site("more = someone<b>@laposte.fr</b>\n", "<p>{{ more }}</p>");
    kit.tells("text/en.ftl, line 4", "holds an e-mail address");
}

#[test]
fn the_marks_of_a_named_text_count_too() {
    let kit = site(
        "bold = <b>One</b>\nmore = Two { bold }\n",
        "<p>{{ more }}</p>",
    );
    let file = "site/text/fr.ftl";
    let french = std::fs::read_to_string(kit.path(file)).unwrap();
    for other in ["deux", "{ bold } { bold }", "<b>Un</b> { bold }"] {
        kit.put(file, french.replace("Two { bold }", other));
        kit.refused("text/fr.ftl, line 5", "more has other marks");
    }
    for same in ["{ bold } deux", "<b>Un</b> deux"] {
        kit.put(file, french.replace("Two { bold }", same));
        assert!(kit.make().is_ok(), "{same}: {:?}", kit.make());
    }
    let kit = site("one = { more }\nmore = { one }\n", "<p>{{ more }}</p>");
    kit.refused("text/", "names itself");
}
