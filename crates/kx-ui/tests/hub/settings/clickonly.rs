//! The click-only note (P13): every view carries it in the keyboard's language beside the page's own note, which it
//! leaves alone; the window shows it when a key reaches Settings.

use super::{SetRig, en, id};
use kx_module_api::HostOs;
use kx_module_api::page::Section;
use kx_ui::i18n::keys::{SET_APPLIES, SET_CLICK_ONLY, SET_NEWER};
use kx_ui::i18n::spelled;

#[test]
fn every_section_carries_the_click_only_note_in_the_keyboards_language() {
    let mut rig = SetRig::new();
    for tag in ["en", "fr", "ar"] {
        rig.lang(tag);
        let t = kx_ui::I18n::new(kx_ui::find(tag).unwrap(), HostOs::Windows);
        for section in Section::ALL {
            rig.go(&spelled(section));
            let view = rig.view();
            assert_eq!(view["clickOnly"], t.text(SET_CLICK_ONLY), "{tag}");
            assert_eq!(view["note"], t.text(SET_APPLIES), "{tag}: page's note");
        }
    }
}

#[test]
fn a_newer_section_keeps_its_note_beside_the_click_only_one() {
    let rig = SetRig::new();
    rig.desk.newer(id("scroll"));
    rig.go("scroll");
    let view = rig.view();
    assert_eq!(view["note"], en().text(SET_NEWER));
    assert_eq!(view["clickOnly"], en().text(SET_CLICK_ONLY));
}
