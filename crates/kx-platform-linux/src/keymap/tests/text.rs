//! A keymap read from the XKB text a compositor sends over EIS: the same keys as the names it was compiled from, each
//! group typing as its layout alone, and no file read for a text that needs one.

use super::defaults;
use crate::keymap::{Rmlvo, compile, from_text};
use xkbcommon::xkb;

/// The whole keymap text `names` compile to, as a compositor writes it for its EIS keyboard.
fn text(n: &Rmlvo) -> String {
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let map = xkb::Keymap::new_from_names(
        &context,
        &n.rules,
        &n.model,
        &n.layout,
        &n.variant,
        None,
        xkb::KEYMAP_COMPILE_NO_FLAGS,
    )
    .unwrap();
    map.get_as_string(xkb::KEYMAP_FORMAT_TEXT_V1)
}

#[test]
fn a_compositors_keymap_text_reads_as_the_names_it_came_from() {
    for (layout, variant) in [
        ("us", ""),
        ("fr", ""),
        ("ara", ""),
        ("us,fr,ara", ",,azerty"),
    ] {
        let n = defaults(layout, variant);
        assert!(from_text(text(&n)) == compile(&n), "{layout}({variant})");
    }
}

#[test]
fn each_group_types_as_its_layout_alone_and_not_as_another() {
    let eis = from_text(text(&defaults("us,fr,ara", ""))).unwrap();
    let alone = |l: &str| compile(&defaults(l, "")).unwrap();
    let (us, fr, ara) = (alone("us"), alone("fr"), alone("ara"));
    assert!(eis.types_like(0, &us, 0) && eis.types_like(1, &fr, 0) && eis.types_like(2, &ara, 0));
    assert!(!eis.types_like(0, &fr, 0) && !eis.types_like(2, &us, 0));
}

#[test]
fn a_text_that_is_no_keymap_or_needs_a_file_is_refused() {
    assert!(from_text(String::new()).is_none());
    assert!(from_text("not a keymap".into()).is_none());
    let includes = r#"xkb_keymap { xkb_keycodes { include "evdev" }; xkb_types { include "complete" };
        xkb_compat { include "complete" }; xkb_symbols { include "pc+us" }; };"#;
    assert!(
        from_text(includes.into()).is_none(),
        "no include path is searched"
    );
}
