//! Holds the site's reader to the crate the app uses: every text of the app, the cases that once differed, and texts put
//! together at random. What this reader takes, the real one must write the same, without an error of its own.

use std::path::Path;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use proptest::prelude::*;

use super::super::fill::{Fact, plain};
use super::super::part::{Key, Part, visit};
use super::super::{TERM, read};
use crate::devtools::paths;
use crate::site::faults::Faults;
use crate::site::texts::Texts;

/// Numbers that take every plural form, and a fraction. Past a hundred, the app gives Fluent the last two digits.
const NUMBERS: [Option<u128>; 8] = [
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(11),
    Some(99),
    Some(100),
    None,
];
/// The form the app names for a fraction.
const FRACTION: &str = "other";

/// The real texts of `files` in `lang`; its errors are told.
fn real(lang: &str, files: &[String]) -> Result<FluentBundle<FluentResource>, String> {
    let mut bundle = FluentBundle::new(vec![lang.parse().unwrap()]);
    // As the app does.
    bundle.set_use_isolating(false);
    for file in files {
        let file = FluentResource::try_new(file.clone()).map_err(|(_, e)| format!("{e:?}"))?;
        bundle.add_resource(file).map_err(|e| format!("{e:?}"))?;
    }
    Ok(bundle)
}

/// The text `id` of `bundle` with the facts by `fact`, or its errors.
fn real_text(
    bundle: &FluentBundle<FluentResource>,
    id: &str,
    facts: &[(String, Fact)],
) -> Result<String, String> {
    let mut args = FluentArgs::new();
    for (name, fact) in facts {
        let value: FluentValue = match fact {
            Fact::Words(words) | Fact::Name(words, _) => words.clone().into(),
            Fact::Number(Some(n)) => u32::try_from(*n).unwrap().into(),
            Fact::Number(None) => FRACTION.into(),
        };
        args.set(name.clone(), value);
    }
    let (message, under) = id.split_once('.').map_or((id, None), |(m, u)| (m, Some(u)));
    let message = bundle.get_message(message).ok_or("no message")?;
    let pattern = match under {
        Some(name) => message.get_attribute(name).ok_or("no attribute")?.value(),
        None => message.value().ok_or("no value")?,
    };
    let mut errors = Vec::new();
    let said = bundle.format_pattern(pattern, Some(&args), &mut errors);
    if errors.is_empty() {
        Ok(said.into_owned())
    } else {
        Err(format!("{errors:?}"))
    }
}

/// The facts the text `id` of `texts` needs, with those of the texts it names: whether each chooses by a number, and the
/// words it chooses by.
fn needs(texts: &Texts, id: &str, found: &mut Vec<(String, bool, Vec<String>)>) {
    visit(&texts.by_id[id].parts, &mut |part| match part {
        Part::Fact(name) => found.push((name.clone(), false, Vec::new())),
        Part::Text(id) => needs(texts, id, found),
        Part::Choice { by, arms, .. } => {
            let words = arms.iter().filter_map(|arm| match &arm.key {
                Key::Word(word) => Some(word.clone()),
                Key::Number(_) => None,
            });
            let words: Vec<_> = words.collect();
            let number = words.iter().any(|w| w == FRACTION || w == "one");
            found.push((by.clone(), number, words));
        }
        _ => {}
    });
}

/// Each set of facts to try on the text `id`: every number, and every word it chooses by.
fn tries(texts: &Texts, id: &str) -> Vec<Vec<(String, Fact)>> {
    let mut found = Vec::new();
    needs(texts, id, &mut found);
    let chosen = |name: &str| {
        found
            .iter()
            .find(|(n, _, words)| n == name && !words.is_empty())
    };
    let fact = |name: &str, at: usize| match chosen(name) {
        Some((_, true, _)) => Fact::Number(NUMBERS[at % NUMBERS.len()]),
        Some((_, false, words)) => Fact::Words(words[at % words.len()].clone()),
        None => Fact::Words(format!("[{name}]")),
    };
    (0..NUMBERS.len())
        .map(|at| {
            let facts = found
                .iter()
                .map(|(name, ..)| (name.clone(), fact(name, at)));
            facts.collect()
        })
        .collect()
}

/// Compares every text of `files` in `lang` with the real crate; gives how many were compared.
fn hold(lang: &str, files: &[String]) -> usize {
    let (mut texts, mut faults) = (Texts::new(lang, false), Faults::default());
    for (at, file) in files.iter().enumerate() {
        texts.add(&format!("file {at}"), file, &mut faults);
    }
    let texts = faults
        .or(texts)
        .unwrap_or_else(|f| panic!("{lang}: {f:#?}"));
    let bundle = real(lang, files).unwrap();
    let mut compared = 0;
    for id in texts.by_id.keys().filter(|id| !id.starts_with(TERM)) {
        for facts in tries(&texts, id) {
            let fact = |name: &str| {
                let found = facts.iter().find(|(n, _)| n == name);
                found
                    .map(|(_, f)| f.clone())
                    .ok_or_else(|| format!("no {name}"))
            };
            // A number shown as such: the app only ever chooses by one.
            let Ok(bits) = texts.say(id, &fact) else {
                continue;
            };
            let ours = plain(&bits).unwrap();
            assert_eq!(
                real_text(&bundle, id, &facts),
                Ok(ours),
                "{lang} {id} {facts:?}"
            );
            compared += 1;
        }
    }
    compared
}

#[test]
fn every_text_of_the_app_is_written_as_the_app_writes_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/kx-ui/i18n");
    let files = paths::files(&dir).unwrap();
    for lang in ["en", "fr", "ar"] {
        let own = files
            .iter()
            .filter(|f| f.file_stem().is_some_and(|s| s == lang));
        let own: Vec<String> = own
            .map(|f| std::fs::read_to_string(dir.join(f)).unwrap())
            .collect();
        assert!(own.len() > 1, "{lang}");
        let messages = own.concat().lines().filter(|l| l.contains(" = ")).count();
        let compared = hold(lang, &own);
        assert!(
            compared >= messages * NUMBERS.len() / 2,
            "{lang}: {compared}"
        );
    }
}

#[test]
fn the_cases_that_once_differed_are_the_same_or_refused() {
    let same = [
        "a =\n    text\n",
        "a = \u{a0}text\u{a0}\n",
        "a = { $b ->\n    [one] one\n    [two] two\n   *[other] more\n }\n",
        "a = { $b ->\n    [0] none\n   *[other] more\n }\n",
        "a = One\n      two\n    three\n\n    four  \n",
        "-t = T\na = { -t }{ b.c }\nb =\n    .c = C\n",
        "a = {\"\\u00A0\\\\\\\"\"}{ \" b \" }\n",
        "a = {\"\\\\u41é\"}\n",
        "a = C:\\u41é \"\\u41é\" \\U1ض\n",
        "# {\"\\u41é\"}\na = A\n# \\u41é\n",
        "a = { $b ->\n    [c] \"\\u41é\"\n   *[d] {\"]\"} \"\\u41é\"\n }\n",
        "a = {\"\\u0041é\\\"\\U000636ض{\"}\\u41é\n",
    ];
    for file in same {
        assert!(hold("ar", &[file.to_owned()]) > 0, "{file:?}");
    }
    let refused = [
        "a = One\n    * two\n",
        "a = One\n    [two]\n",
        "a = One\n\ttwo\n",
        "a = One\n# note\n    two\n",
        "-t = T\n    .n = N\na = { -t.n }\n",
        "a = {\"\\u41\"}\n",
        "-t = { $b }\na = { -t }\n",
        "a = { 1.0 }\n",
    ];
    for file in refused {
        assert!(read(file, false).iter().any(Result::is_err), "{file:?}");
    }
    for twice in [
        "a =\n    .n = N\na = A\n",
        "a = A\na =\n    .n = N\n",
        "a = A\n    .n = N\n    .n = N\n",
    ] {
        let (mut texts, mut faults) = (Texts::new("en", false), Faults::default());
        texts.add("a", twice, &mut faults);
        let faults = faults.or(()).unwrap_err();
        assert!(faults[0].why.ends_with("is written twice"), "{faults:?}");
    }
}

/// Pieces of Fluent files, put together at random.
const PIECES: &str = "a_=_ b_=_ -t_=_ \n \n____ \n____.n_=_ { } \" { \\ \\u0041 \\u41 $f $form -t b a.n [one] [other] [0] *[other] \
    *[x] -> # \t . word \u{a0} 1 1.5 NUMBER(1) <b> </b> é ض {\" \\u41é \\U1F60ض";

/// A file made of those pieces, which starts as a text.
fn file() -> impl Strategy<Value = String> {
    let all: Vec<String> = PIECES.split(' ').map(|p| p.replace('_', " ")).collect();
    let some = prop::collection::vec(prop::sample::select(all), 1..12);
    some.prop_map(|p| format!("a = {}\nb = B\n", p.concat()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]
    #[test]
    fn what_this_reader_takes_the_real_one_writes_the_same(file in file()) {
        let (mut texts, mut faults) = (Texts::new("ar", false), Faults::default());
        texts.add("a", &file, &mut faults);
        let facts = [
            ("f".to_owned(), Fact::Words("F".to_owned())),
            ("form".to_owned(), Fact::Number(Some(1))),
        ];
        let fact = |name: &str| {
            let found = facts.iter().find(|(n, _)| n == name);
            found.map(|(_, f)| f.clone()).ok_or_else(String::new)
        };
        if faults.none() && let Ok(ours) = texts.say("a", &fact) {
            let bundle = real("ar", std::slice::from_ref(&file));
            prop_assert!(bundle.is_ok(), "{file:?}");
            let got = real_text(&bundle.unwrap(), "a", &facts);
            prop_assert_eq!(got, Ok(plain(&ours).unwrap()), "{:?}", file);
        }
    }
}
