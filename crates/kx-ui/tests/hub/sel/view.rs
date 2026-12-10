//! The strip's JSON: each keycap once, in one order, with its id, word and done word in the keyboard's language, worded
//! again when that language or the `[ui] language` setting changes, the legend as two flags, the strip's reader name
//! and the selection screen's scale.

use super::{heard, sel, spot, strip, ticked, usual, view};
use crate::Rig;
use kx_module_api::HostOs;
use kx_module_api::ports::{BASE_DPI, ChipsView, KeyboardFace, Legend, SelChip};
use kx_ui::i18n::keys::{SEL_NAME, SEL_WORD, sel_chip_id};
use kx_ui::{AUTO, I18n, UiSettings, Wake, find};
use serde_json::Value;
use std::sync::Arc;

/// The text of `key` in shipped language `tag`.
fn word(tag: &str, key: &str) -> String {
    I18n::new(find(tag).unwrap(), HostOs::Windows).text(key)
}

#[test]
fn the_json_names_each_chip_with_its_word_and_done_word_the_legend_and_the_scale() {
    let rig = Rig::new();
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&view(1)).unwrap();
    let shown = sel(&rig);
    let chips = shown["chips"].as_array().unwrap();
    let ids: Vec<&str> = chips.iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids, SelChip::ALL.map(sel_chip_id), "Arabic flips text only");
    let words: Vec<&str> = chips.iter().map(|c| c["word"].as_str().unwrap()).collect();
    assert_eq!(words, ["Copy", "Cut", "Paste", "Translate"]);
    let done: Vec<&str> = chips.iter().map(|c| c["done"].as_str().unwrap()).collect();
    assert_eq!(done, ["Copied", "Cut", "Pasted", "Opening"]);
    assert_eq!(shown["name"], "Selection actions");
    assert_eq!(shown["acted"], Value::Null);
    assert_eq!(shown["scale"], 1.0);
    let scaled = strip(2, spot(100, 300, BASE_DPI * 5 / 4), None, Legend::Both);
    bus.publish(&scaled).unwrap();
    assert_eq!(sel(&rig)["scale"], 1.25, "the selection screen's scale");
}

/// QML draws one keycap per chip, so the hub keeps them in `SelChip::ALL`'s order (ADR-0020), at most one each.
#[test]
fn the_keycaps_keep_their_order_once_each_whatever_the_view_sends() {
    let rig = Rig::new();
    let (bus, _sent, _subs) = heard(&rig);
    let (copy, cut, translate) = (SelChip::Copy, SelChip::Cut, SelChip::Translate);
    let mixed = ChipsView::Shown {
        round: 1,
        chips: vec![translate, copy, translate, cut, copy],
        spot: usual(),
        acted: None,
        legend: Legend::Both,
        to: None,
    };
    bus.publish(&mixed).unwrap();
    let shown = sel(&rig);
    let chips = shown["chips"].as_array().unwrap();
    let ids: Vec<&str> = chips.iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids, [copy, cut, translate].map(sel_chip_id));
}

/// Strip `round` by the usual line with both legends, Translate opening in `to`.
fn aimed(round: u32, to: Option<&str>) -> ChipsView {
    shown_as(round, to, Legend::Both)
}

/// Strip `round` by the usual line with `legend`, Translate opening in `to`.
fn shown_as(round: u32, to: Option<&str>, legend: Legend) -> ChipsView {
    ChipsView::Shown {
        round,
        chips: SelChip::ALL.to_vec(),
        spot: usual(),
        acted: None,
        legend,
        to: to.map(str::to_owned),
    }
}

/// Each keycap's badge and tip on the strip shown.
fn marks(rig: &Rig) -> Vec<(String, String)> {
    let shown = sel(rig);
    let chips = shown["chips"].as_array().unwrap().clone();
    let text = |v: &Value| v.as_str().unwrap().to_owned();
    chips
        .iter()
        .map(|c| (text(&c["badge"]), text(&c["tip"])))
        .collect()
}

#[test]
fn translate_carries_its_targets_badge_and_names_it_in_the_keyboards_language() {
    let tips = [
        ("en", "Translate into Arabic"),
        ("fr", "Traduire en arabe"),
        ("ar", "الترجمة إلى العربية"),
    ];
    for (tag, tip) in tips {
        let (rig, _host) = crate::words::speaking(tag, 4);
        let (bus, _sent, _subs) = heard(&rig);
        bus.publish(&aimed(1, Some("ar"))).unwrap();
        let got = marks(&rig);
        assert_eq!(got[3], ("AR".to_owned(), tip.to_owned()), "{tag}");
        let plain = (String::new(), String::new());
        assert_eq!(got[0], plain, "{tag}: no tip repeats the word shown");
    }
}

#[test]
fn with_no_target_translate_has_no_badge_nor_tip_and_an_unnamed_one_keeps_its_code() {
    let rig = Rig::new();
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&aimed(1, None)).unwrap();
    assert_eq!(marks(&rig)[3], (String::new(), String::new()));
    bus.publish(&aimed(2, Some("pt-BR"))).unwrap();
    assert_eq!(marks(&rig)[3], ("PT-BR".to_owned(), String::new()));
}

#[test]
fn while_words_hide_each_tip_is_its_word_and_a_named_target_still_names_it() {
    let rig = Rig::new();
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&shown_as(1, None, Legend::Icons)).unwrap();
    let words = ["Copy", "Cut", "Paste", "Translate"].map(str::to_owned);
    assert_eq!(
        marks(&rig).into_iter().map(|m| m.1).collect::<Vec<_>>(),
        words
    );
    bus.publish(&shown_as(2, Some("ar"), Legend::Icons))
        .unwrap();
    let got = marks(&rig);
    assert_eq!(got[3].1, "Translate into Arabic");
    assert_eq!(got[0].1, "Copy");
}

#[test]
fn the_json_shows_icons_words_or_both_as_the_view_says() {
    let rig = Rig::new();
    let (bus, _sent, _subs) = heard(&rig);
    for (round, legend) in (1..).zip(Legend::ALL) {
        bus.publish(&strip(round, usual(), None, legend)).unwrap();
        let read = sel(&rig);
        let flags = (read["icons"].as_bool(), read["words"].as_bool());
        let want = (Some(legend.icons()), Some(legend.words()));
        assert_eq!(flags, want, "{legend:?}");
    }
}

#[test]
fn the_words_follow_the_keyboards_language() {
    for tag in ["fr", "ar"] {
        let (rig, _host) = crate::words::speaking(tag, 4);
        let (bus, _sent, _subs) = heard(&rig);
        bus.publish(&ticked(1, SelChip::Translate)).unwrap();
        let shown = sel(&rig);
        let want = SelChip::ALL.map(|c| word(tag, &format!("{SEL_WORD}{}", sel_chip_id(c))));
        let chips = shown["chips"].as_array().unwrap();
        let got: Vec<&str> = chips.iter().map(|c| c["word"].as_str().unwrap()).collect();
        assert_eq!(got, want, "{tag}");
        assert_eq!(shown["name"], word(tag, SEL_NAME), "{tag}");
    }
}

#[test]
fn a_new_language_rewords_a_kept_strip() {
    let (rig, face, _host) = crate::texts::rig("en", "en", AUTO);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&view(1)).unwrap();
    assert_eq!(sel(&rig)["chips"][0]["word"], "Copy");
    rig.wakes();
    crate::texts::switch(&rig, &face, "fr");
    assert!(rig.wakes().contains(&Wake::Sel), "QML words it again");
    assert_eq!(sel(&rig)["chips"][0]["word"], "Copier");
}

#[test]
fn a_new_language_setting_rewords_a_kept_strip() {
    let (rig, face, mut host) = crate::texts::rig("en", "en", AUTO);
    let (bus, _sent, _subs) = heard(&rig);
    bus.publish(&view(1)).unwrap();
    assert_eq!(sel(&rig)["chips"][0]["word"], "Copy");
    rig.wakes();
    let mut settings = UiSettings::from_defaults().unwrap();
    "fr".clone_into(&mut settings.language);
    let shown: Arc<dyn KeyboardFace> = face;
    rig.hub.attach(settings, shown, host.handle());
    assert!(rig.wakes().contains(&Wake::Sel), "a [ui] language change");
    assert_eq!(sel(&rig)["chips"][0]["word"], "Copier");
}
