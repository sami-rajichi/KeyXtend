//! Where the caret may stop in a word with harakat, where caret keys should take it in right-to-left text, and whether
//! the keys moved it the way right-to-left text moves.

use kx_mod_keyboard::legend::is_mark;

use crate::p13cfg::Move;

/// Where the caret may stop in `word`, in UTF-16 units: at the start, before each letter and at the end, never before a
/// mark.
pub fn stops(word: &str) -> Vec<usize> {
    let mut at = 0;
    let mut out = Vec::new();
    for c in word.chars() {
        if at == 0 || !is_mark(c) {
            out.push(at);
        }
        at += c.len_utf16();
    }
    out.push(at);
    out
}

/// Where the caret should be after each of `keys` in right-to-left `word`, starting at its end, where typing leaves it.
pub fn expected(word: &str, keys: &[Move]) -> Vec<usize> {
    let s = stops(word);
    let last = s.len() - 1;
    let mut i = last;
    let step = |k: &Move| {
        i = match k {
            Move::Home => 0,
            Move::End => last,
            Move::Left => (i + 1).min(last),
            Move::Right => i.saturating_sub(1),
        };
        s[i]
    };
    keys.iter().map(step).collect()
}

/// True when `caret`, read after each of `keys` from the end of `word`, moved at least once and always as in
/// right-to-left text: Left on, Right back. Home and End say nothing, as they go to the same ends either way.
pub fn reads_rtl(word: &str, keys: &[Move], caret: &[usize]) -> bool {
    let before = std::iter::once(word.encode_utf16().count()).chain(caret.iter().copied());
    let moves = keys.iter().zip(before.zip(caret.iter().copied()));
    let mut ways = moves.filter_map(|(&k, (was, now))| way(k, was, now));
    let first = ways.next();
    first.is_some_and(|rtl| rtl && ways.all(|rtl| rtl))
}

/// Whether key `k`, moving the caret from `was` to `now`, went as in right-to-left text; none if it says nothing.
fn way(k: Move, was: usize, now: usize) -> Option<bool> {
    match k {
        _ if was == now => None,
        Move::Left => Some(now > was),
        Move::Right => Some(now < was),
        Move::Home | Move::End => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::p13cfg::Move::*;

    /// Marhaban with four harakat: meem, fatha, reh, sukun, hah, fatha, beh, fathatan, alef.
    const WORD: &str = "مَرْحَبًا";

    #[test]
    fn the_caret_stops_before_each_letter_and_at_the_end() {
        assert_eq!(stops(WORD), [0, 2, 4, 6, 8, 9]);
        assert!(!is_mark(WORD.chars().next().expect("a letter")));
    }

    #[test]
    fn the_start_is_a_stop_even_before_a_mark() {
        assert_eq!(stops("\u{064E}\u{0645}"), [0, 1, 2]);
    }

    #[test]
    fn in_right_to_left_text_left_goes_on_and_right_goes_back() {
        let keys = [End, Right, Right, Left, Home, Left, End, Left, Home, Right];
        assert_eq!(expected(WORD, &keys), [9, 8, 6, 8, 0, 2, 9, 9, 0, 0]);
    }

    #[test]
    fn the_configured_keys_visit_every_stop_and_both_ends_twice() {
        let g = crate::config::load().expect("kx-gates.toml loads").g7;
        let seen = expected(&g.word, &g.keys);
        assert!(stops(&g.word).iter().all(|s| seen.contains(s)), "{seen:?}");
        let at = |i: usize| seen.windows(2).filter(|w| w[0] == i && w[1] == i).count();
        assert!(
            at(0) > 0 && at(g.word.encode_utf16().count()) > 0,
            "no push past an end: {seen:?}"
        );
        assert!(
            reads_rtl(&g.word, &g.keys, &seen),
            "the wanted caret reads right to left"
        );
    }

    #[test]
    fn a_caret_that_moves_as_right_to_left_text_reads_right_to_left_even_inside_a_letter() {
        let keys = [Right, Right, Left];
        assert!(reads_rtl(WORD, &keys, &[8, 6, 8]));
        assert!(
            reads_rtl(WORD, &keys, &[8, 7, 8]),
            "the stops are judged apart"
        );
    }

    #[test]
    fn a_caret_that_moves_as_left_to_right_text_does_not() {
        let keys = [Home, Right, Left];
        assert!(!reads_rtl(WORD, &keys, &[0, 2, 0]));
        assert!(
            !reads_rtl(WORD, &[Right, Left], &[8, 6]),
            "one wrong move is enough"
        );
    }

    #[test]
    fn a_caret_that_never_moved_says_nothing_about_its_way() {
        assert!(!reads_rtl(WORD, &[Home, End], &[0, 9]));
        assert!(
            !reads_rtl(WORD, &[Left, Left], &[9, 9]),
            "pushed past the end"
        );
        assert!(!reads_rtl(WORD, &[], &[]));
    }
}
