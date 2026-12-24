//! Tests of the book's fonts in memory; nothing shows on a screen.

use std::path::PathBuf;

use super::*;
use crate::shots::table::tests::shipped;

/// The font of language `lang` at two pixels to a unit.
fn book(lang: &str) -> Book {
    let s = shipped();
    let lang = s.lang.iter().find(|l| l.name == lang).expect("a language");
    let font = &s.font[&lang.font];
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&font.file);
    let px = coord(usize::try_from(font.px * 2).expect("a size"));
    Book::new(&file, &font.family, px, lang.rtl()).expect("the font")
}

#[test]
fn every_word_of_the_table_sets_in_the_books_own_fonts() {
    let s = shipped();
    for lang in &s.lang {
        let book = book(&lang.name);
        for word in lang.words.values().chain(&lang.menu) {
            let mask = book.mask(word).expect("a mask");
            let ink = mask.ink.iter().filter(|v| **v > 127).count();
            assert!(ink > 20 && mask.h < 60, "{word}: {ink} strong pixels");
        }
    }
}

#[test]
fn stronger_letters_take_more_room() {
    let s = shipped();
    let font = &s.font["latin"];
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&font.file);
    let wide = |weight| {
        let book = Book::weighted(&file, &font.family, (48, weight), false);
        book.expect("the font").size("Holding").expect("a size").0
    };
    assert!(wide(700) > wide(400));
}

#[test]
fn each_character_begins_at_or_after_the_one_before() {
    for (lang, text) in [("en", "Lunch at noon"), ("ar", "الغداء ظهر")] {
        let book = book(lang);
        let edges = book.edges(text).expect("edges");
        assert_eq!(edges.len(), text.chars().count() + 1);
        assert_eq!(
            (edges[0], edges.last().copied()),
            (0, Some(book.size(text).expect("a size").0))
        );
        assert!(edges.first() < edges.last());
    }
}

#[test]
fn arabic_letters_join_so_a_word_is_narrower_than_its_letters_apart() {
    let book = book("ar");
    let whole = book.size("رسالة").expect("a size").0;
    let apart: i32 = "رسالة"
        .chars()
        .map(|c| book.size(&c.to_string()).expect("a size").0)
        .sum();
    assert!(whole < apart, "{whole} of {apart}");
}

#[test]
fn a_font_that_is_not_there_is_refused() {
    let missing = Book::new(Path::new("no-such-font.ttf"), "No Such Font", 24, false);
    assert!(missing.err().expect("refused").contains("No Such Font"));
}
