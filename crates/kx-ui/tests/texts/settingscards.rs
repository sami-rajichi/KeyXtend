//! The Settings cards' lines and the Look page's note (P13): every shipped theme and every design of a
//! choice drawn as cards or keys has its line under its card's name in each language, and Light or dark its note.

use crate::all;
use crate::pages::owners;
use kx_module_api::page::{ChoiceSource, Choices, Control, Row, Section, Style};
use kx_theme::Themes;
use kx_ui::I18n;
use kx_ui::i18n::{aside_key, line_key};

/// The Arabic letters, which an Arabic line holds.
const ARABIC: std::ops::RangeInclusive<char> = '\u{600}'..='\u{6FF}';

/// The ids of `row`'s cards: the themes kx-theme ships for a sourced row, else its page's names or its words.
fn ids(row: &Row, themes: &Themes) -> Vec<String> {
    match &row.control {
        Control::Choice(Choices::From(ChoiceSource::Themes)) => {
            themes.list.iter().map(|t| t.look.id.clone()).collect()
        }
        Control::Choice(Choices::Listed(list)) => list
            .iter()
            .enumerate()
            .map(|(at, v)| {
                let word = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
                row.names.get(at).cloned().unwrap_or(word)
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Every card of every page: its row's section and key, and its id.
fn cards() -> Vec<(Section, String, String)> {
    let themes = Themes::shipped().expect("the tokens load");
    let mut found = Vec::new();
    for owner in owners() {
        let drawn = owner
            .page
            .rows
            .iter()
            .filter(|r| matches!(r.style, Some(Style::Cards | Style::Keys)));
        for row in drawn {
            let each = ids(row, &themes).into_iter();
            found.extend(each.map(|id| (row.section, row.key.clone(), id)));
        }
    }
    found
}

/// True when `t`'s own file holds `key` and its `text` is filled and, in Arabic, written in it.
fn reads(t: &I18n, key: &str, text: Option<String>) -> bool {
    let arabic = t.lang().rtl;
    let worded = |s: String| !s.is_empty() && (!arabic || s.chars().any(|c| ARABIC.contains(&c)));
    t.has(key) && text.is_some_and(worded)
}

#[test]
fn every_theme_and_key_design_has_its_line_in_every_language() {
    let (cards, themes) = (cards(), Themes::shipped().expect("the tokens load"));
    assert!(
        cards.len() > themes.list.len(),
        "the themes and the key designs are read"
    );
    for t in all() {
        for (section, key, id) in &cards {
            let line = t.set_line(*section, key, id);
            let at = line_key(*section, key, id);
            assert!(reads(&t, &at, line), "{}: {at}", t.lang().tag);
        }
    }
}

#[test]
fn the_look_pages_note_reads_in_every_language() {
    let (section, key) = (Section::Look, "mode");
    for t in all() {
        let note = t.set_aside(section, key);
        assert!(
            reads(&t, &aside_key(section, key), note),
            "{}",
            t.lang().tag
        );
    }
}
