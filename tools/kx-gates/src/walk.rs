//! What a screen reader meets on the product keyboard, by board key: keys UI Automation lacks, keys with no name or no
//! way to press them, and character keys not named as the product names what their layout types. G10 and G26 check
//! these; G2 and G4 click the character keys that type.
#![cfg(windows)]

use kx_mod_keyboard::{LegendMods, legend};
use kx_module_api::ports::{KeyChars, LayoutId, LayoutSource, Scan, Slot};
use kx_platform_windows::{WinLayouts, layouts};

use crate::board;
use crate::keymap::KeyRead;

/// A character key in one layout: its scan code and id, what it types with no modifier, or with Caps Lock alone when
/// read so (empty when nothing), which gives its name, and what one press types at once (none for a dead key or one
/// that types nothing printable).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharKey {
    /// Its scan code.
    pub scan: Scan,
    /// Its board id.
    pub id: String,
    /// What it types with no modifier, or with Caps Lock alone when read so.
    pub base: String,
    /// What one press types at once.
    pub types: Option<String>,
}

impl CharKey {
    /// A key whose base is `base` and that types `types`, for tests, which find keys by id; its scan code is none.
    #[cfg(test)]
    pub fn new(id: &str, base: &str, types: Option<&str>) -> Self {
        Self {
            scan: Scan::new(0),
            id: id.into(),
            base: base.into(),
            types: types.map(Into::into),
        }
    }
}

/// What a key types with no modifier, when that is a printable character at once; a dead key waits for the next.
pub fn typed_by(k: &KeyChars) -> Option<String> {
    let live = !k.dead.contains(&Slot::Base);
    (live && layouts::is_printable(&k.base)).then(|| k.base.clone())
}

/// The board's character keys in `layout`.
pub fn char_keys(layout: LayoutId) -> Result<Vec<CharKey>, String> {
    char_keys_in(layout, false)
}

/// The board's character keys in `layout` as the keyboard names them with Caps Lock `caps` and no latch.
pub fn char_keys_in(layout: LayoutId, caps: bool) -> Result<Vec<CharKey>, String> {
    let key = |((scan, id), c): KeyAt| char_key(scan, id, &c, caps);
    Ok(key_chars(layout)?.into_iter().map(key).collect())
}

/// A board character key's scan code and id, with all one layout types with it, slot by slot.
pub type KeyAt = ((Scan, String), KeyChars);

/// The board's character keys in `layout`.
pub fn key_chars(layout: LayoutId) -> Result<Vec<KeyAt>, String> {
    let keys = board::char_keys()?;
    let scans: Vec<_> = keys.iter().map(|(sc, _)| *sc).collect();
    let chars = WinLayouts.keys(layout, &scans);
    Ok(keys.into_iter().zip(chars).collect())
}

/// Key `id` at `scan` typing `c`, its `base` what it types with Caps Lock `caps` and no latch, by the keyboard's own
/// rule (`legend::typed`); `types` stays what a press with neither types.
pub fn char_key(scan: Scan, id: String, c: &KeyChars, caps: bool) -> CharKey {
    let mods = LegendMods {
        caps,
        ..LegendMods::default()
    };
    CharKey {
        scan,
        id,
        types: typed_by(c),
        base: legend::typed(c, mods).to_owned(),
    }
}

/// The first button UI Automation lists with board id `id`.
fn find<'a>(read: &'a [KeyRead], id: &str) -> Option<&'a KeyRead> {
    read.iter().find(|k| k.id == id)
}

/// The board ids UI Automation did not list.
pub fn missing(read: &[KeyRead], ids: &[String]) -> Vec<String> {
    ids.iter()
        .filter(|id| find(read, id).is_none())
        .cloned()
        .collect()
}

/// The board keys a screen reader would call only "button"; a character key in `want` that types nothing may.
pub fn unnamed(read: &[KeyRead], ids: &[String], want: &[CharKey]) -> Vec<String> {
    let types_nothing = |id: &str| want.iter().any(|c| c.id == id && c.base.is_empty());
    let blank = |id: &&String| {
        let empty = find(read, id).is_some_and(|k| k.name.trim().is_empty());
        empty && !types_nothing(id)
    };
    ids.iter().filter(blank).cloned().collect()
}

/// The board keys Narrator and NVDA cannot press: no Invoke pattern.
pub fn not_invokable(read: &[KeyRead], ids: &[String]) -> Vec<String> {
    let stuck = |id: &&String| find(read, id).is_some_and(|k| !k.invokable);
    ids.iter().filter(stuck).cloned().collect()
}

/// True when `name` is how the product names a key whose base is `base`: marks it has words for by any name but the
/// marks, bare or drawn (G10's run records the words), and anything else as drawn, marks on a dotted circle.
fn named_right(name: &str, base: &str) -> bool {
    let drawn = legend::shown(base);
    if legend::mark_names(base).is_empty() {
        name == drawn
    } else {
        !name.trim().is_empty() && name != base && name != drawn
    }
}

/// Character keys not named as the product names what their layout types, as `id: "got" for "base"`.
pub fn misnamed(read: &[KeyRead], want: &[CharKey]) -> Vec<String> {
    let wrong = |c: &CharKey| {
        let k = find(read, &c.id)?;
        let right = named_right(&k.name, &c.base);
        (!right).then(|| format!("{}: {:?} for {:?}", c.id, k.name, c.base))
    };
    want.iter().filter_map(wrong).collect()
}

#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::RECT;

    use super::*;

    fn key(id: &str, name: &str, invokable: bool) -> KeyRead {
        KeyRead {
            id: id.into(),
            name: name.into(),
            rect: RECT::default(),
            invokable,
        }
    }

    /// Part of the walk recorded from the debug app on 2026-10-01 (US layout in front).
    fn recorded() -> Vec<KeyRead> {
        vec![
            key(
                "QGuiApplication.KbWindow_QMLTYPE_17.Button",
                "Smaller",
                true,
            ),
            key("esc", "Escape", true),
            key("c-0x0029", "`", true),
            key("c-0x0010", "q", true),
            key("caps", "Caps Lock", true),
            key("c-0x0056", "\\", true),
            key("power", "Power", true),
        ]
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_key_counts_only_when_it_types_a_printable_character_at_once() {
        let k = |base: &str, dead: Vec<Slot>| KeyChars {
            base: base.into(),
            dead,
            ..KeyChars::default()
        };
        assert_eq!(typed_by(&k("a", vec![])), Some("a".to_string()));
        assert_eq!(typed_by(&k("ض", vec![])), Some("ض".to_string()));
        assert_eq!(
            typed_by(&k("^", vec![Slot::Base])),
            None,
            "a dead key waits"
        );
        assert_eq!(typed_by(&k("^", vec![Slot::Shift])), Some("^".to_string()));
        for nothing in ["", " ", "\r", "\u{1b}"] {
            assert_eq!(typed_by(&k(nothing, vec![])), None, "{nothing:?}");
        }
    }

    #[test]
    fn with_caps_lock_on_a_key_is_named_as_it_types_then() {
        let k = |base: &str, caps: &str| KeyChars {
            base: base.into(),
            shift: caps.into(),
            caps: caps.into(),
            ..KeyChars::default()
        };
        let named = |c: &KeyChars, caps| char_key(Scan::new(0x10), "c-0x0010".into(), c, caps).base;
        assert_eq!(named(&k("q", "Q"), false), "q");
        assert_eq!(named(&k("q", "Q"), true), "Q", "a letter takes its capital");
        assert_eq!(named(&k("&", "1"), true), "1", "AZERTY's digit row flips");
        assert_eq!(
            named(&k("ض", ""), true),
            "ض",
            "Caps Lock that types nothing falls back"
        );
    }

    #[test]
    fn the_recorded_walk_names_and_presses_every_key_it_lists() {
        let read = recorded();
        let board = ids(&["esc", "c-0x0029", "c-0x0010", "caps", "c-0x0056", "power"]);
        assert_eq!(missing(&read, &board), [""; 0]);
        assert_eq!(unnamed(&read, &board, &[]), [""; 0]);
        assert_eq!(not_invokable(&read, &board), [""; 0]);
        let want = [
            CharKey::new("c-0x0010", "q", Some("q")),
            CharKey::new("c-0x0056", "\\", Some("\\")),
            CharKey::new("c-0x0029", "`", Some("`")),
        ];
        assert_eq!(misnamed(&read, &want), [""; 0]);
    }

    #[test]
    fn a_lost_unnamed_stuck_or_misnamed_key_is_named() {
        let mut read = recorded();
        read[2].name = " ".into();
        read[3].invokable = false;
        let board = ids(&["esc", "c-0x0029", "c-0x0010", "lang"]);
        assert_eq!(missing(&read, &board), ["lang"]);
        assert_eq!(unnamed(&read, &board, &[]), ["c-0x0029"]);
        assert_eq!(not_invokable(&read, &board), ["c-0x0010"]);
        let want = [
            CharKey::new("c-0x0010", "й", Some("й")),
            CharKey::new("lang", "x", None),
        ];
        assert_eq!(misnamed(&read, &want), [r#"c-0x0010: "q" for "й""#]);
    }

    #[test]
    fn a_key_that_types_nothing_may_go_unnamed() {
        let mut read = recorded();
        read[2].name = String::new();
        let board = ids(&["c-0x0029", "c-0x0010"]);
        let want = [
            CharKey::new("c-0x0029", "", None),
            CharKey::new("c-0x0010", "q", Some("q")),
        ];
        assert_eq!(unnamed(&read, &board, &want), [""; 0]);
        assert_eq!(misnamed(&read, &want), [""; 0]);
        let types = [CharKey::new("c-0x0029", "`", Some("`"))];
        assert_eq!(unnamed(&read, &board, &types), ["c-0x0029"]);
    }

    /// True when a key read as `name` is named right for a key whose base is `base`.
    fn named(name: &str, base: &str) -> bool {
        let want = [CharKey::new("c-0x0010", base, None)];
        misnamed(&[key("c-0x0010", name, true)], &want).is_empty()
    }

    #[test]
    fn a_key_that_types_named_marks_is_said_in_words_never_by_the_marks() {
        let (fatha, shadda_fatha) = ("\u{064E}", "\u{0651}\u{064E}");
        assert!(
            named("فتحة", fatha) && named("Fatha", fatha),
            "in the keyboard's language"
        );
        assert!(named("شدّة مع فتحة", shadda_fatha));
        for bare in [fatha, "\u{25CC}\u{064E}", " ", ""] {
            assert!(!named(bare, fatha), "{bare:?}");
        }
    }

    #[test]
    fn a_key_that_types_another_mark_is_named_on_a_dotted_circle() {
        let alef = "\u{0670}";
        assert!(named("\u{25CC}\u{0670}", alef));
        assert!(!named(alef, alef), "a bare mark has no base to sit on");
    }
}
