//! What later pages need: words for a page without its script, small raised signs, the page's icon, an address with
//! several questions, a picture that only decorates, and names in the script's data.

use super::{Kit, page};

const AT: &str = "pages/10-one.html, line 5";

#[test]
fn a_page_may_speak_to_readers_without_a_script_and_raise_a_sign() {
    let made = page("<noscript><p>{{ title }}<sup>{{ $version }}</sup></p></noscript>").make();
    let made = made.unwrap();
    assert!(
        made.contains("<noscript><p>Title en<sup>1.2.3</sup></p></noscript>"),
        "{made}"
    );
}

#[test]
fn the_shell_gives_the_page_its_icon_as_data() {
    let kit = Kit::new();
    let shell = std::fs::read_to_string(kit.path("site/shell.html")).unwrap();
    let with = |link: &str| {
        let link = format!("{link}<title>");
        kit.put("site/shell.html", shell.replace("<title>", &link));
    };
    with("<link rel=\"icon\" href=\"{{ @picture dot.svg }}\">");
    let made = kit.make().unwrap();
    assert!(
        made.contains("<link rel=\"icon\" href=\"data:image/svg+xml;base64,"),
        "{made}"
    );
    for (link, why) in [
        (
            "<link rel=\"stylesheet\" href=\"{{ @picture dot.svg }}\">",
            "may not load",
        ),
        ("<link href=\"{{ @picture dot.svg }}\">", "may not load"),
        ("<link rel=\"icon\" href=\"a.png\">", "needs a picture"),
    ] {
        with(link);
        kit.refused("shell.html, line 4", why);
    }
    page("<link rel=\"icon\" href=\"{{ @picture dot.svg }}\">").refused(AT, "may not stand here");
}

#[test]
fn an_address_may_ask_several_questions() {
    let made = page("<a href=\"{{ $repository }}/new?a=1&b=2;c\">{{ title }}</a>")
        .make()
        .unwrap();
    assert!(made.contains("/demo/new?a=1&amp;b=2;c\">"), "{made}");
    page("<a href=\"{{ $repository }}/new?a=1&amp;b=2\">{{ title }}</a>")
        .refused(AT, "is left over");
}

#[test]
fn only_a_picture_marked_as_decoration_needs_no_description() {
    let image = "<img src=\"{{ @picture dot.svg }}\" alt=\"\"";
    let made = page(&format!("{image} role=\"presentation\">"))
        .make()
        .unwrap();
    assert!(made.contains("alt=\"\" role=\"presentation\">"), "{made}");
    page(&format!("{image} role=\"img\">")).refused(AT, "alt needs its description");
    page("<img src=\"{{ @picture dot.svg }}\" role=\"presentation\">").refused(AT, "alt needs");
}

#[test]
fn the_scripts_data_takes_names_with_capitals_and_colours() {
    let data = |json: &str| {
        page(&format!(
            "<script type=\"application/json\">{json}</script>"
        ))
    };
    let fine =
        "{\"leftClick\": \"rightClick\", \"inks\": [\"#1B1B1B\", \"#0000001F\", \"key_mod\"]}";
    assert!(data(fine).make().unwrap().contains(fine));
    for bad in [
        "\"Hello\"",
        "\"left click\"",
        "\"#12\"",
        "{\"Two words\": 1}",
        "\"leftClick!\"",
    ] {
        data(bad).refused(AT, "is typed here");
    }
}
