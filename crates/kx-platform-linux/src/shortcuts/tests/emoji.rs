//! The emoji chord, which the desktop matches by character: the key that types it plainly in the layout in use, else a
//! borrowed keycode, else nothing at all. KDE's Emoji Selector is asked over D-Bus instead, in every layout.

use super::*;
use crate::inject::Op;

/// The X11 keycodes of the keys right of M: `,` `.` on a US board.
const KEY_AB08: u8 = 59;
const KEY_AB09: u8 = 60;
const SPARE: u8 = 200;

/// US English, French and Arabic on the two keys, with the shifted character of each.
fn three() -> Keymap {
    let keys = |us: [char; 2], fr: [char; 2], ar: [char; 2]| {
        let two = |c: [char; 2]| group(Kind::Two, &c.map(sym));
        vec![two(us), two(fr), two(ar)]
    };
    let held = vec![group(Kind::One, &[bare(0xffeb)]); 3];
    keymap(vec![
        (SUPER, held),
        (KEY_AB08, keys([',', '<'], [';', '.'], ['و', ','])),
        (KEY_AB09, keys(['.', '>'], [':', '/'], ['ز', '.'])),
    ])
}

/// The emoji shortcut's plan on `desk` in `layout`, with a keycode to borrow or none.
fn emoji(desk: Desk, layout: u32, spare: Option<u8>) -> Result<Plan, ShortcutError> {
    let map = three();
    let at = Here {
        spare,
        ..here(desk, &map, layout)
    };
    plan(table(), at, &id("emoji"), &[])
}

/// The presses of Super with the spare keycode bound to ".".
fn lent() -> Plan {
    let mut ops = vec![Op::Bind(SPARE, '.')];
    ops.extend(taps(&[SUPER], SPARE));
    ops.extend([Op::Settle, Op::Unbind(SPARE)]);
    Plan::Keys(ops)
}

#[test]
fn the_chord_is_the_first_the_layout_types_plainly() {
    let english = Ok(Plan::Keys(taps(&[SUPER], KEY_AB09)));
    assert_eq!(emoji(Desk::Gnome, 0, Some(SPARE)), english);
    let french = Ok(Plan::Keys(taps(&[SUPER], KEY_AB08)));
    assert_eq!(emoji(Desk::Gnome, 1, Some(SPARE)), french, "Super+;");
}

#[test]
fn a_layout_without_either_borrows_a_keycode_and_types_nothing_of_its_own() {
    assert_eq!(emoji(Desk::Gnome, 2, Some(SPARE)), Ok(lent()), "Arabic");
    assert_eq!(
        emoji(Desk::Other, 1, Some(SPARE)),
        Ok(lent()),
        "other desktops too"
    );
    let refused = Err(ShortcutError::Refused { sent: 0, total: 4 });
    assert_eq!(emoji(Desk::Gnome, 2, None), refused, "Wayland lends none");
}

#[test]
fn kde_asks_its_emoji_selector_whatever_the_layout_and_session() {
    for layout in 0..3 {
        for spare in [Some(SPARE), None] {
            let asked = emoji(Desk::Kde, layout, spare);
            assert_eq!(
                asked,
                Ok(Plan::Call(Call::Emoji)),
                "layout {layout}, {spare:?}"
            );
        }
    }
    assert!(!table().emoji.shortcut.is_empty());
}

#[test]
fn a_tip_names_the_first_chord() {
    let known = table().known(Desk::Gnome, |_| true);
    let emoji = known.iter().find(|s| s.id == id("emoji")).unwrap();
    assert_eq!(emoji.steps.len(), 1);
    assert_eq!(emoji.steps[0].key.as_str(), "period");
}
