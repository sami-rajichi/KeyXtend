//! What the page offers: a release's files, the one command, and the parts that wait behind a switch.

use super::super::no_release;
use super::{Kit, page};

const AT: &str = "pages/10-one.html, line 5";
/// A part that waits for its switch, with a text and a link of its own.
const PART: &str = "{{ @when support }}<p>{{ more }} <a href=\"{{ $support }}\">{{ title }}</a></p>{{ @end }}<p>{{ dot }}</p>";
const MORE: &str = "more = Give\n";

/// A site with that part, whose switch is as `on`.
fn parted(on: bool) -> Kit {
    let mut kit = Kit::new();
    kit.text(MORE, PART);
    kit.config.parts.get_mut("support").unwrap().on = on;
    kit
}

#[test]
fn each_language_has_its_own_command() {
    let mut kit = page("<code>{{ $command }}</code><code>{{ $winget }}</code>");
    kit.config.parts.get_mut("winget").unwrap().on = true;
    let made = kit.make().unwrap();
    for lang in super::LANGS {
        assert!(made.contains(&format!("<code>get {lang} | sh</code>")));
    }
    assert!(made.contains("<code>winget get A.Demo</code>"), "{made}");
}

#[test]
fn each_language_has_its_own_agreement() {
    let made = page("<a href=\"{{ $agreement }}\">{{ title }}</a>");
    let made = made.make().unwrap();
    for lang in super::LANGS {
        assert!(made.contains(&format!("/demo/blob/v1.2.3/terms/{lang}.md\">")));
    }
}

#[test]
fn a_part_shows_only_while_its_switch_is_on() {
    let made = parted(true).make().unwrap();
    assert!(made.contains("Give <a href=\"https://example.com/sponsors/maker\">"));
    let made = parted(false).make().unwrap();
    for left in ["Give", "sponsors", "@when", "@end"] {
        assert!(!made.contains(left), "{left}: {made}");
    }
    assert!(made.contains("<p>A dot</p>"), "{made}");
}

#[test]
fn a_part_that_is_off_is_still_read() {
    let mut kit = parted(false);
    kit.text(MORE, &PART.replace("more", "gone"));
    kit.tells(AT, "no text is named gone");
    kit = parted(false);
    kit.text(
        MORE,
        &PART.replace("$support }}", "$repository }}/../other"),
    );
    kit.tells(AT, "off the site's list");
}

#[test]
fn what_a_part_gives_stands_nowhere_while_it_is_off() {
    let mut kit = page("<code>{{ $winget }}</code>");
    let faults = kit.make().unwrap_err();
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("holds what the part winget gives"));
    kit.config.parts.get_mut("winget").unwrap().on = true;
    assert!(kit.make().is_ok());
}

#[test]
fn a_page_whose_version_is_no_release_says_so() {
    let told = no_release("0.0.0").unwrap();
    assert!(told.contains("only to look at"), "{told}");
    assert_eq!(no_release("1.0.0"), None);
}

#[test]
fn a_part_that_is_not_whole_is_refused() {
    let bad = [
        ("{{ @when sale }}<br>{{ @end }}", "no part is named sale"),
        ("{{ @when support }}<br>", "never ends"),
        ("{{ @end }}", "ends no part"),
        ("<i>{{ @when support }}</i>{{ @end }}", "in another element"),
        ("{{ @when support }}<i>{{ @end }}</i>", "in another element"),
        (
            "{{ @when support }}<br>{{ @when winget }}",
            "inside another",
        ),
        (
            "{{ @when support }}<i id=\"a\"></i>{{ @end }}",
            "gives an id",
        ),
        ("{{ title }} {{ @when support }}", "stand alone"),
        ("{{ @when support }}{{ @end }}", "stand alone"),
    ];
    for (body, why) in bad {
        page(&format!("<br>{body}")).tells(AT, why);
    }
}

#[test]
fn a_link_to_a_file_no_release_makes_is_refused() {
    let link = |to: &str| page(&format!("<a href=\"{to}\">{{{{ title }}}}</a>"));
    for good in ["{{ $installer-url }}", "{{ $repository }}/releases"] {
        assert!(link(good).make().is_ok(), "{good}");
    }
    link("{{ $rpm-url }}").tells(AT, "no fact is named rpm-url");
    for file in [
        "/releases/download/v1.2.3/Demo.rpm",
        "/releases/download/v1.2.2/Demo-1.2.3.exe",
        "/releases/latest/download/Demo-1.2.3.exe",
        "/releases/Download/v1.2.3/Demo-1.2.3.exe",
        "/Releases/download/v1.2.3/Demo-1.2.3.exe",
        "/releases/%64ownload/v1.2.3/Demo-1.2.3.exe",
        "/%72eleases/download/v1.2.3/Demo-1.2.3.exe",
        "/releases/tag/v1.2.2",
    ] {
        let kit = link(&format!("{{{{ $repository }}}}{file}"));
        kit.refused(AT, "the site's list");
    }
}
