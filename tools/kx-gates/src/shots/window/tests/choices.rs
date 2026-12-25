//! Tests of the cards and the words that a row of Settings gives to choose from, of the key at a row's end, and of the
//! rows of Keyboard parts.

use super::*;
use crate::shots::window::choices::THEMES;

/// `r` in units from the corner of `w`, the window at two pixels to a unit.
fn from_corner(w: &Window, r: Rect) -> [i32; 4] {
    let r = area::within(r, w.at);
    [r.x, r.y, r.w, r.h].map(|v| v / 2)
}

/// The words of the look `theme` in the language `lang` of the shipped table.
fn words(theme: &str, lang: &str) -> Words {
    let (table, themes) = (shipped(), Themes::shipped().expect("themes"));
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join(&table.window.fonts);
    let lang = table
        .lang
        .iter()
        .find(|l| l.name == lang)
        .expect("a language");
    let look = &themes.find(theme).expect("a theme").look;
    Words::new(&themes.shape.settings, look, lang, &fonts).expect("words")
}

#[test]
fn the_themes_have_a_card_each_in_the_products_order_over_the_row_under_them() {
    let (w, look) = (window(), on("ui.theme"));
    let cards = THEMES.map(|t| w.part(&format!("{THEME}.{t}"), &look).expect("a card"));
    let shipped = Themes::shipped().expect("themes").list;
    assert_eq!(
        shipped.iter().map(|t| &*t.look.id).collect::<Vec<_>>(),
        THEMES
    );
    assert_eq!(from_corner(&w, cards[0]), [232, 90, 126, 3 * 74 + 2 * 6]);
    assert_eq!(
        cards[2].x + cards[2].w,
        w.at.x + 2 * 630,
        "up to the page's end"
    );
    let mode = w.part("settings.row.ui.mode", &look).expect("a row");
    assert_eq!(mode.y - cards[0].y - cards[0].h, 2 * 6);
    assert_eq!(
        w.choices(&look, None),
        cards,
        "no words, so the cards alone"
    );
    assert_eq!(w.part("settings.theme.native", &on("mouse.hold_ms")), None);
}

#[test]
fn the_designs_of_the_language_key_stand_as_cards_under_their_rows_own() {
    let (w, langs) = (window(), on("keyboard.lang_key"));
    let all = w.choices(&langs, None);
    let row = w
        .part("settings.row.keyboard.lang_key", &langs)
        .expect("a row");
    assert_eq!((all.len(), all[0].x, all[0].h), (3, row.x, 2 * 234));
    assert_eq!(all[0].y, row.y + row.h + 2 * 6);
    assert!(all[0].y + all[0].h < w.at.y + w.at.h);
}

#[test]
fn the_words_of_a_choice_stand_side_by_side_up_to_the_rows_end_as_the_look_draws_them() {
    let (w, look) = (window(), on("ui.theme"));
    for lang in ["en", "fr", "ar"] {
        // Native sinks them into a well: 2 units around, 2 between; ET66 has keys 5 apart.
        for (theme, around, apart) in [("native", 4, 4), ("et66", 0, 10)] {
            let all = w.choices(&look, Some(&words(theme, lang)));
            assert_eq!(all.len(), 6, "{lang} {theme}: three cards and three words");
            let row = w.part("settings.row.ui.mode", &look).expect("a row");
            let [light, dark, auto] = [3, 4, 5].map(|n| all[n]);
            assert_eq!(auto.x + auto.w, row.x + row.w - 24 - around);
            assert!(
                (auto.x - dark.x - dark.w - apart).abs() <= 1,
                "{lang} {theme}"
            );
            assert!(
                (dark.x - light.x - light.w - apart).abs() <= 1,
                "{lang} {theme}"
            );
            assert!(auto.w > dark.w && auto.h == 2 * 36 && light.x > row.x);
            assert_eq!(auto.y - row.y, (row.h - auto.h) / 2);
        }
    }
    let none = w.choices(&on("mouse.hold_ms"), Some(&words("et66", "en")));
    assert_eq!(none, [], "a page without a choice");
}

#[test]
fn a_row_that_does_something_has_one_small_key_at_its_end() {
    let (w, size) = (window(), on("keyboard.reset_size"));
    let row = w
        .part("settings.row.keyboard.reset_size", &size)
        .expect("a row");
    let act = w.act(row);
    assert_eq!((act.w, act.h, act.x + act.w), (72, 72, row.x + row.w - 24));
    assert_eq!(act.y - row.y, (row.h - act.h) / 2);
}

#[test]
fn the_parts_of_the_keyboard_have_lower_rows_each_with_a_switch() {
    let kinds = include_str!("../../../../../../crates/kx-ui/src/settings/kinds.rs");
    assert!(kinds.contains("[Self::Sizes, Self::Mode, Self::WordMenu]"));
    let w = window();
    let mut at = on("keyboard.side");
    at.turn(true, w.span());
    let id = "settings.row.keyboard.side";
    assert_eq!(w.button(id, 0, &at).map(|b| b.w), Some(84), "no switch yet");
    click(&mut at, id).expect("done");
    assert!(at.parts());
    let rows = PARTS.map(|p| w.part(&format!("{ROW}.{p}"), &at).expect("a row"));
    let tops = rows.map(|r| from_corner(&w, r));
    let want = [0, 1, 2, 3].map(|n| [232, 90 + n * 62, 398, 56]);
    assert_eq!(tops, want);
    let switch = w.button(id, 0, &at).expect("its switch");
    assert_eq!(switch.x + switch.w, rows[3].x + rows[3].w - 24);
    assert!(switch.y > rows[3].y && w.part("settings.head.advanced", &at).is_none());
}
