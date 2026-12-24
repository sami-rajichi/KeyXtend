//! Personal data in any source: an e-mail address, a person's folder, or a web address that is no example's.

use super::{Kit, SVG, page};

/// What names a person or a real place, by what a fault says of it.
const PERSONAL: [(&str, &str); 19] = [
    ("Write to someone@example.org", "an e-mail address"),
    ("C:\\Users\\Someone\\Desktop", "a person's folder"),
    ("c:/users/someone", "a person's folder"),
    ("/home/someone/x", "a person's folder"),
    ("/Users/someone", "a person's folder"),
    ("See https://example.org/a", "a web address"),
    ("See http://example.org", "a web address"),
    ("See www.example.net", "a web address"),
    ("See example.net/a", "a web address"),
    ("See youtube.com/@someone", "a web address"),
    ("See www.instagram.com/@someone", "a web address"),
    ("See someone.fr", "a web address"),
    ("See someone.tn/a", "a web address"),
    ("(someone.fr)…", "a web address"),
    ("«someone.fr»؟", "a web address"),
    ("Voir Someone.FR, merci", "a web address"),
    ("See github.com/someone", "a web address"),
    ("someone{\"@\"}laposte.fr", "an e-mail address"),
    ("someone{\" \"}(at) laposte.fr", "a web address"),
];

#[test]
fn a_text_with_personal_data_is_refused_without_repeating_it() {
    for (words, what) in PERSONAL {
        let kit = Kit::new();
        kit.text(&format!("more = {words}\n"), "<p>{{ more }}</p>");
        let faults = kit.make().unwrap_err();
        let want = format!("site/text/ar.ftl, line 4: holds {what}");
        let told = faults.iter().any(|f| f.starts_with(&want));
        assert!(told, "{words}: {faults:?}");
        assert!(
            !faults.concat().to_lowercase().contains("someone"),
            "{faults:?}"
        );
    }
}

#[test]
fn personal_data_put_together_from_parts_is_refused() {
    let kit = Kit::new();
    kit.text(
        "-who = someone\nmore = { -who }@laposte.fr\n",
        "<p>{{ more }}</p>",
    );
    kit.tells("text/en.ftl, line 5", "holds an e-mail address");
    kit.text(
        "one = someone@\nmore = { one }laposte.fr\n",
        "<p>{{ more }}</p>",
    );
    kit.tells("text/en.ftl, line 5", "holds an e-mail address");
}

#[test]
fn made_up_data_passes() {
    let fine = [
        "name@example.com",
        "https://example.com/a",
        "www.example.com",
        "https://shop.example.com",
        "C:\\Users",
        "a @ b",
        "KeyXtend-1.0.exe",
        "e.g. this",
        "1.5",
        "KeyXtend-1.0-test",
        "Open settings.toml, then a.png.",
        "The @ key",
        "someone@",
        "www.example.org",
        "www.example.org/a",
    ];
    for words in fine {
        let kit = Kit::new();
        kit.text(&format!("more = {words}\n"), "<p>{{ more }}</p>");
        assert!(kit.make().is_ok(), "{words}: {:?}", kit.make());
    }
}

#[test]
fn every_kind_of_source_is_read() {
    let mail = "someone@example.org";
    let cases = [
        ("styles/10-a.css", format!("a {{ }}\n/* {mail} */\n")),
        ("scripts/10-a.js", format!("let a;\n// {mail}\n")),
        (
            "pictures/en/shot.svg",
            format!("<svg>\n<!-- {mail} --></svg>"),
        ),
    ];
    for (file, body) in cases {
        let kit = Kit::new();
        kit.put(&format!("site/{file}"), body);
        kit.refused(&format!("{file}, line 2"), "holds an e-mail address");
    }
    page(&format!("<!-- {mail} -->"))
        .refused("pages/10-one.html, line 5", "holds an e-mail address");
    let kit = Kit::new();
    kit.put("art/dot.svg", format!("{SVG}<!-- {mail} -->"));
    let faults = kit.make().unwrap_err();
    assert_eq!(faults, ["art/dot.svg, line 1: holds an e-mail address"]);
}

#[test]
fn an_address_with_an_invisible_letter_or_inside_another_is_refused() {
    let hidden = [
        "See someone.\u{200e}fr",
        "See someone.\u{200c}fr",
        "See youtube.\u{ad}com/@someone",
        "Write to someone\u{200f}@example.org",
        "In x\u{200b}/home/someone/a",
        "See https://example.com/?u=https://example.org",
        "See https://example.com/demo?u=https://example.com/a=http://example.org",
    ];
    let passes = |words: &&&str| {
        let kit = Kit::new();
        kit.text(&format!("more = {words}\n"), "<p>{{ more }}</p>");
        kit.make().is_ok()
    };
    let missed: Vec<_> = hidden.iter().filter(passes).collect();
    assert!(missed.is_empty(), "{missed:?}");
    let fine = [
        "See https://example.com/?u=https://example.com/demo",
        "اضغط\u{200f}.\u{200f} ثم",
    ];
    assert!(fine.iter().all(|words| passes(&words)), "{fine:?}");
}

#[test]
fn a_translators_note_may_name_a_text() {
    let kit = Kit::new();
    let noted = |note: &str| kit.text(&format!("{note}\nmore = More\n"), "<p>{{ more }}</p>");
    noted("# As in welcome.hold");
    assert!(kit.make().is_ok(), "{:?}", kit.make());
    for (note, why) in [
        ("# By someone@example.org", "an e-mail address"),
        ("## See www.example.net", "a web address"),
        ("# See https://example.org/a", "a web address"),
        ("# In /home/someone/x", "a person's folder"),
        ("other = See\n    # someone.fr", "a web address"),
    ] {
        noted(note);
        kit.tells("text/en.ftl, line ", why);
    }
}
