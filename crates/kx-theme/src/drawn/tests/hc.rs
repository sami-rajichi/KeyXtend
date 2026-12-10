//! High contrast as drawn: every pair reads, each opaque pair is one of the pairs Windows' contrast themes make, and
//! the page and layout dots are system colours in each contrast theme.

use super::*;
use crate::hc::schemes::{WINDOWS, set};

#[test]
fn high_contrast_draws_every_pair_readably() {
    let low = all_low(&hc());
    assert!(low.is_empty(), "{low:#?}");
}

/// The sample set, then Windows' six contrast themes, each with its name.
fn schemes() -> Vec<(String, SysLook)> {
    let on = |c| SysLook {
        contrast: Some(c),
        ..SysLook::default()
    };
    let mut all = vec![("sample".to_owned(), on(HC))];
    all.extend(WINDOWS.map(|(name, hex)| (name.to_owned(), on(set(hex)))));
    all
}

/// Each key's dots, lit then unlit, with the key's ink: the language key's Cycle design and the Next key.
const DOTS: [(&str, &str, &str); 2] = [
    (CYCLE_LIT, CYCLE_DOT, "legend_mod"),
    (NEXT_LIT, NEXT_DOT, "legend_act"),
];

/// In `v`, each key's lit dot at rest is `lit` and its unlit one its key's ink, and both read at 3:1 on the key in
/// every state.
fn dots_read(at: &str, v: &LookView, lit: Option<Rgba>) {
    let all = drawn(v, TEST_ROW_PX);
    let rest = |n: &str| all.iter().find(|d| d.name == format!("{n}, rest"));
    for (on, off, ink) in DOTS {
        assert_eq!(rest(on).map(|d| d.ink), lit, "{at}: {on}");
        let unlit = rest(off).map(|d| d.ink);
        assert_eq!(unlit, Some(token(v, ink)), "{at}: {off}");
        let named = |d: &&Drawn| d.name.starts_with(on) || d.name.starts_with(off);
        for d in all.iter().filter(named) {
            let ratio = d.ratio();
            assert!(ratio >= WCAG_SHAPES, "{at}: {} is {ratio:.2}:1", d.name);
        }
    }
}

/// Windows marks a selected item in Highlight against the text colour, so the lit dot is Highlight and an unlit one its
/// key's ink, unfaded; each reads at 3:1 on its key in every state (P13, 2026-12-03).
#[test]
fn in_high_contrast_a_lit_dot_is_highlight_and_an_unlit_one_its_keys_ink_each_3_to_1_on_its_key() {
    let t = themes();
    for (scheme, sys) in schemes() {
        let highlight = sys.contrast.map(|c| Rgba::from(c.highlight));
        for (at, v) in views(&t, &sys) {
            dots_read(&format!("{scheme} {at}"), &v, highlight);
        }
    }
}

/// The pairs Windows' contrast themes are made to read: text on its own background, Highlight marks on a window, and
/// the window's pair swapped.
fn system_pairs() -> Vec<(Rgba, Rgba)> {
    let c = |x: [u8; 4]| Rgba::from(x);
    vec![
        (c(HC.window_text), c(HC.window)),
        (c(HC.highlight), c(HC.window)),
        (c(HC.button_text), c(HC.button)),
        (c(HC.highlight_text), c(HC.highlight)),
        (c(HC.window), c(HC.window_text)),
    ]
}

/// A lit dot, which alone may be Highlight on its key, as Windows marks a selected item.
fn lit_dot(d: &Drawn) -> bool {
    let on_key = (Rgba::from(HC.highlight), Rgba::from(HC.button));
    let lit = [CYCLE_LIT, NEXT_LIT].iter().any(|n| d.name.starts_with(n));
    lit && (d.ink, d.bg) == on_key
}

/// Each pair of `all` in full-strength system colours that is none of Windows' pairs nor a lit dot on its key, as
/// `<name> mixes <ink> on <bg>`.
fn stray(all: Vec<Drawn>) -> Vec<String> {
    let pairs = system_pairs();
    let system = [
        HC.window,
        HC.window_text,
        HC.highlight,
        HC.highlight_text,
        HC.button,
        HC.button_text,
    ]
    .map(Rgba::from);
    // Faded marks blend their ink; only full-strength inks are system colours. A step's number on its ink is the
    // picture's own colour, which high contrast keeps.
    all.into_iter()
        .filter(|d| system.contains(&d.ink) && !d.name.starts_with(crate::drawn::snip::NUMBER))
        .filter(|d| !pairs.contains(&(d.ink, d.bg)) && !lit_dot(d))
        .map(|d| format!("{} mixes {:?} on {:?}", d.name, d.ink, d.bg))
        .collect()
}

#[test]
fn in_high_contrast_each_opaque_pair_is_one_windows_pairs() {
    let t = themes();
    for (at, v) in views(&t, &hc()) {
        let stray = stray(drawn(&v, TEST_ROW_PX));
        assert!(stray.is_empty(), "{at}: {stray:#?}");
    }
}

#[test]
fn only_a_lit_dot_may_be_highlight_on_a_key() {
    let c = |x: [u8; 4]| Rgba::from(x);
    let on_key = |name: &str| Drawn {
        name: format!("{name}, rest"),
        ink: c(HC.highlight),
        bg: c(HC.button),
        min: WCAG_SHAPES,
    };
    assert_eq!(
        stray(vec![on_key(CYCLE_LIT), on_key(NEXT_LIT)]),
        Vec::<String>::new()
    );
    let label = stray(vec![on_key("legend_mod on key_mod")]);
    assert_eq!(label.len(), 1, "a label in Highlight on its key: {label:?}");
}
