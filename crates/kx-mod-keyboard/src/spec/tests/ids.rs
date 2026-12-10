//! Key ids and roles: character ids follow scan codes, and every key is listed once with its role.

use super::*;
use kx_module_api::ports::Toggle;

#[test]
fn character_ids_name_their_scan_code() {
    assert_eq!(char_id(Scan::new(0x2C)), "c-0x002C");
    assert_eq!(char_id(Scan::new(0xE035)), "c-0xE035");
    assert!(Role::Char.sends() && Role::Latch(LatchRole::of(Latch::Win)).sends());
    assert!(!Role::Lang.sends() && !Role::Later.sends() && !Role::Clip.sends());
    assert!(!Role::Snip.sends());
    assert!(!Role::Assist(Assist::RClick).sends());
}

#[test]
fn each_side_key_has_its_live_role() {
    let s = BoardSpec::shipped().unwrap();
    let role = |id: &str| s.side.iter().find(|k| k.id == id).unwrap().role;
    assert_eq!(role("rclick"), Role::Assist(Assist::RClick));
    assert_eq!(role("grab"), Role::Assist(Assist::Grab));
    assert_eq!(
        (role("shortcuts"), role("clip"), role("power"), role("fill")),
        (Role::Layer, Role::Clip, Role::Power, Role::Fill)
    );
    assert_eq!((role("mic"), role("snip")), (Role::Voice, Role::Snip));
    assert_eq!(role("settings"), Role::Settings);
    let now = |r: Role| {
        let panels = matches!(r, Role::Clip | Role::Fill | Role::Voice | Role::Snip);
        panels
            || matches!(
                r,
                Role::Assist(_) | Role::Layer | Role::Power | Role::Settings
            )
    };
    assert!(
        s.side.iter().all(|k| now(k.role)),
        "no side key waits for later"
    );
    assert!(Role::Settings.side_only() && !Role::Settings.sends());
    assert_eq!(Toggle::from(Assist::RClick), Toggle::RightClick);
    assert_eq!(Toggle::from(Assist::Grab), Toggle::Grab);
}

#[test]
fn an_unknown_mouse_assist_mode_is_refused() {
    let text = BOARD.replace("assist = \"grab\"", "assist = \"scroll\"");
    assert!(matches!(BoardSpec::read(&text), Err(BoardError::Parse(_))));
}

/// Each character key's id, by its scan code.
fn char_ids(s: &BoardSpec) -> std::collections::HashMap<Scan, String> {
    let keys = (0..s.rows.len()).flat_map(|r| s.row_keys(r));
    let chars = keys.filter_map(|k| match k {
        RowKey::Char { id, sc } => Some((sc, id)),
        RowKey::Named(_) => None,
    });
    chars.collect()
}

#[test]
fn a_key_keeps_its_id_when_a_key_is_added_before_it() {
    let before = spec();
    let mut after = spec();
    let Some(RowItem::Chars(run)) = after.rows[3].get_mut(1) else {
        panic!("row 4 starts with Shift, then its character run");
    };
    run.chars.insert(0, Scan::new(0x59));
    let moved = char_ids(&after);
    for (sc, id) in char_ids(&before) {
        assert_eq!(moved[&sc], id, "{sc}");
    }
}

#[test]
fn roles_list_every_key_once_with_its_role_and_code() {
    let s = spec();
    let roles = s.roles();
    let find = |id: &str| roles.iter().find(|r| r.0 == id).map(|r| (r.1, r.2));
    assert_eq!(roles.len(), crate::geom::board(&s, 0.0, 1.0).keys.len());
    let q = char_id(Scan::new(0x10));
    assert_eq!(find(&q), Some((Role::Char, Some(Scan::new(0x10)))));
    assert_eq!(find("esc"), Some((Role::Send, Some(Scan::new(0x01)))));
    assert_eq!(find("lang"), Some((Role::Lang, None)));
    assert_eq!(find("mic"), Some((Role::Voice, None)));
    assert_eq!(find("snip"), Some((Role::Snip, None)));
    assert_eq!(find("settings"), Some((Role::Settings, None)));
    let chars = roles.iter().filter(|r| r.1 == Role::Char).count();
    assert_eq!(chars, s.char_scans().len());
}
