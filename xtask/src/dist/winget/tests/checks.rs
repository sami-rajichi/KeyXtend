//! Tests of the checks that keep the listing's table and texts within winget's rules, and its commands whole.

use super::*;

/// Right-to-left text draws dashes that follow it on the wrong side, so each command is whole and Arabic leads.
#[test]
fn every_command_follows_latin_text_and_arabic_starts_with_arabic() {
    let (_, texts) = real();
    for (lang, text) in &texts {
        let d = &text.description;
        for (at, _) in d.match_indices(" --") {
            let before = d[..at].chars().next_back();
            assert!(
                before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '}'),
                "{lang} at {at}"
            );
        }
    }
    let first = texts["ar"].description.chars().find(|c| c.is_alphabetic());
    assert!(first.is_some_and(|c| !c.is_ascii()), "{first:?}");
}

#[test]
fn a_text_outside_winget_limits_is_refused() {
    let broken: [fn(&mut Texts); 5] = [
        |t| t.get_mut("en").unwrap().short = "x".repeat(257),
        |t| {
            let tags = &mut t.get_mut("en").unwrap().tags;
            tags.push(tags[0].clone());
        },
        |t| t.get_mut("fr").unwrap().tags = (0..17).map(|n| n.to_string()).collect(),
        |t| t.get_mut("ar").unwrap().tags.push("x".repeat(41)),
        |t| t.get_mut("en").unwrap().license = "ab".into(),
    ];
    for (n, change) in broken.iter().enumerate() {
        let (listing, mut texts) = real();
        change(&mut texts);
        let got = made_with(&listing, &texts, VERSION).map(|_| ());
        assert!(
            matches!(got, Err(DistError::Listing(_))),
            "change {n}: {got:?}"
        );
    }
}

#[test]
fn a_listing_that_cannot_serve_is_refused() {
    let broken: [fn(&mut Listing); 8] = [
        |l| l.identifier = "KeyXtend".into(),
        |l| l.identifier = "Sami Rajichi.KeyXtend".into(),
        |l| l.identifier = format!("{}.KeyXtend", "x".repeat(33)),
        |l| {
            l.locales.remove("ar");
        },
        |l| l.files.locale = "{id}.locale.yaml".into(),
        |l| l.release = "releases/tag".into(),
        |l| {
            l.limits.insert("Tags".into(), [5, 4]);
        },
        |l| l.out = "../winget".into(),
    ];
    let languages = shipped().languages;
    for (n, change) in broken.iter().enumerate() {
        let (mut listing, _) = real();
        change(&mut listing);
        assert!(listing.check(&languages).is_err(), "change {n}");
    }
    let (mut listing, texts) = real();
    listing.arch.clear();
    let got = made_with(&listing, &texts, VERSION).map(|_| ());
    assert!(matches!(got, Err(DistError::Listing(_))), "{got:?}");
}

#[test]
fn texts_in_another_language_or_without_the_switch_are_refused() {
    let languages = shipped().languages;
    let (_, texts) = real();
    let mut more = texts.clone();
    let en = more["en"].clone();
    more.insert("de".into(), en);
    let mut fewer = texts.clone();
    fewer.remove("fr");
    let mut silent = texts;
    silent.get_mut("ar").unwrap().description = "لا شيء".into();
    for (n, t) in [more, fewer, silent].iter().enumerate() {
        assert!(listing::check_texts(t, &languages).is_err(), "case {n}");
    }
}
