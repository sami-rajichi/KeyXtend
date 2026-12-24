//! A text left behind in another language.

use super::Kit;

/// A site whose text `more` is `en`, `fr` and `ar` in the three languages.
fn site(more: [&str; 3]) -> Kit {
    let kit = Kit::new();
    kit.text("-app = K\nmore = X\n", "<p>{{ more }}</p>");
    for (lang, more) in super::LANGS.iter().zip(more) {
        let file = format!("site/text/{lang}.ftl");
        let texts = std::fs::read_to_string(kit.path(&file)).unwrap();
        let kept = texts.lines().filter(|l| !l.starts_with("more"));
        let kept: Vec<&str> = kept.collect();
        kit.put(
            &file,
            format!("{}\nmore = {more} {{ -app }}\n", kept.join("\n")),
        );
    }
    kit
}

#[test]
fn an_arabic_text_without_an_arabic_letter_is_refused() {
    site(["Press", "Appuyez", "Press"]).refused(
        "text/ar.ftl, line 5",
        "more holds no letter of its language",
    );
}

#[test]
fn a_longer_text_that_equals_the_english_one_is_refused() {
    let same = "is the same as in the first language";
    site(["Press it now", "Press it now", "اضغط الآن"]).refused("text/fr.ftl, line 5", same);
    let arabic = "Press it now الآن";
    site([arabic, "Appuyez", arabic]).refused("text/ar.ftl, line 5", same);
}

#[test]
fn facts_names_and_short_texts_may_be_the_same() {
    let fine = [
        ["Installation", "Installation", "التثبيت"],
        ["Page 1 / 2 – 3:", "Page 1 / 2 – 3:", "صفحة"],
        [
            "{ $version } { $product } { $maker }",
            "{ $version } { $product } { $maker }",
            "{ $version } { $product } { $maker }",
        ],
        ["1.5 –", "1.5 –", "1.5 –"],
    ];
    for more in fine {
        let kit = site(more);
        assert!(kit.make().is_ok(), "{more:?}: {:?}", kit.make());
    }
}
