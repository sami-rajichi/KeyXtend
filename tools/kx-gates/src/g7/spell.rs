//! The keyboard's key clicks that type a word, each key read by the keyboard's own legend rule: a key that types the
//! character at once, else Shift and that key, with Shift clicked again when latches stay until clicked.

use kx_mod_keyboard::LegendMods;
use kx_mod_keyboard::legend;
use kx_module_api::ports::KeyChars;

/// How the keyboard is set while it types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mods {
    /// Caps Lock is on.
    pub caps: bool,
    /// Latches stay until clicked again (`[keyboard] modifiers = "stay"`).
    pub stay: bool,
}

/// The key ids to click, in order, to type `word` with `keys`, each character key's id and what it types, latching
/// Shift with key `shift` where needed; an error names the first character no key types at once.
pub fn clicks(
    keys: &[(String, KeyChars)],
    word: &str,
    shift: &str,
    m: Mods,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for c in word.chars() {
        out.extend(clicks_for(keys, c, shift, m)?);
    }
    Ok(out)
}

/// The clicks that type `c` at once: its key, else Shift, its key, and Shift again when latches stay.
fn clicks_for(
    keys: &[(String, KeyChars)],
    c: char,
    shift: &str,
    m: Mods,
) -> Result<Vec<String>, String> {
    let plain = LegendMods {
        caps: m.caps,
        ..LegendMods::default()
    };
    if let Some(id) = typing(keys, c, plain) {
        return Ok(vec![id]);
    }
    let shifted = LegendMods {
        shift: true,
        ..plain
    };
    let id = typing(keys, c, shifted)
        .ok_or_else(|| format!("no key types U+{:04X} at once in this layout", u32::from(c)))?;
    let again = m.stay.then(|| shift.to_owned());
    Ok([Some(shift.to_owned()), Some(id), again]
        .into_iter()
        .flatten()
        .collect())
}

/// The id of the first of `keys` that types `c` at once with `m`, as the keyboard reads it; a dead state never does.
fn typing(keys: &[(String, KeyChars)], c: char, m: LegendMods) -> Option<String> {
    let mut buf = [0; 4];
    let want = c.encode_utf8(&mut buf);
    let types =
        |k: &KeyChars| legend::slot(k, m).is_some_and(|s| !k.is_dead(s) && k.get(s) == want);
    keys.iter()
        .find(|(_, k)| types(k))
        .map(|(id, _)| id.clone())
}

#[cfg(test)]
mod tests {
    use kx_module_api::ports::Slot;

    use super::*;

    /// Marhaban with four harakat: meem, fatha, reh, sukun, hah, fatha, beh, fathatan, alef.
    const WORD: &str = "مَرْحَبًا";
    const SHIFT: &str = "shift";

    /// A key typing `base` alone and `shift` with Shift.
    fn key(id: &str, base: &str, shift: &str) -> (String, KeyChars) {
        let chars = KeyChars {
            base: base.into(),
            shift: shift.into(),
            ..KeyChars::default()
        };
        (id.into(), chars)
    }

    /// The Arabic (101) keys the word needs, read as the layout gives them.
    fn arabic() -> Vec<(String, KeyChars)> {
        vec![
            key("q", "ض", "\u{064E}"),
            key("w", "ص", "\u{064B}"),
            key("p", "ح", "؛"),
            key("f", "ب", "["),
            key("h", "ا", "أ"),
            key("l", "م", "/"),
            key("x", "ء", "\u{0652}"),
            key("v", "ر", "{"),
        ]
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn each_letter_is_its_key_and_each_haraka_shift_and_its_key() {
        let got = clicks(&arabic(), WORD, SHIFT, Mods::default());
        let want = [
            "l", SHIFT, "q", "v", SHIFT, "x", "p", SHIFT, "q", "f", SHIFT, "w", "h",
        ];
        assert_eq!(got, Ok(ids(&want)));
    }

    #[test]
    fn with_latches_that_stay_shift_is_clicked_again_after_its_key() {
        let stay = Mods {
            stay: true,
            ..Mods::default()
        };
        let got = clicks(&arabic(), "مَ", SHIFT, stay);
        assert_eq!(got, Ok(ids(&["l", SHIFT, "q", SHIFT])));
    }

    #[test]
    fn caps_lock_reads_each_key_as_the_keyboard_does() {
        let mut a = key("a", "a", "A");
        a.1.caps = "A".into();
        a.1.caps_shift = "a".into();
        let caps = Mods {
            caps: true,
            ..Mods::default()
        };
        assert_eq!(clicks(&[a.clone()], "A", SHIFT, caps), Ok(ids(&["a"])));
        assert_eq!(
            clicks(&[a.clone()], "a", SHIFT, caps),
            Ok(ids(&[SHIFT, "a"]))
        );
        assert_eq!(
            clicks(&[a], "A", SHIFT, Mods::default()),
            Ok(ids(&[SHIFT, "a"]))
        );
    }

    #[test]
    fn a_character_no_key_types_at_once_is_named() {
        let e = clicks(&arabic(), "مت", SHIFT, Mods::default()).expect_err("no teh");
        assert!(e.contains("U+062A"), "{e}");
        let mut dead = key("e", "\u{0301}", "");
        dead.1.dead = vec![Slot::Base];
        let e = clicks(&[dead], "\u{0301}", SHIFT, Mods::default()).expect_err("a dead key");
        assert!(e.contains("U+0301"), "{e}");
    }
}
