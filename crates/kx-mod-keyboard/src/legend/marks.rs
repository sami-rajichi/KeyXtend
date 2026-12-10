//! Arabic marks on a legend: which characters are marks, the dotted circle a bare mark sits on, and the names readers
//! hear for the harakat.

use std::ops::RangeInclusive;

/// Drawn before Arabic marks that have no letter before them, so they have a base to sit on.
const DOTTED_CIRCLE: char = '\u{25CC}';
/// Arabic harakat, from fathatan to sukun.
pub(super) const HARAKAT: RangeInclusive<char> = '\u{064B}'..='\u{0652}';

/// True for an Arabic haraka, which sits on the letter before it.
#[must_use]
pub fn is_haraka(c: char) -> bool {
    HARAKAT.contains(&c)
}

/// Arabic combining marks besides the harakat: Quranic signs, maddah and hamza marks, the superscript alef,
/// and the small high and low signs (Unicode's Arabic nonspacing marks).
const MORE_MARKS: [RangeInclusive<char>; 7] = [
    '\u{0610}'..='\u{061A}',
    '\u{0653}'..='\u{065F}',
    '\u{0670}'..='\u{0670}',
    '\u{06D6}'..='\u{06DC}',
    '\u{06DF}'..='\u{06E4}',
    '\u{06E7}'..='\u{06E8}',
    '\u{06EA}'..='\u{06ED}',
];

/// True for any Arabic combining mark: a haraka or another mark that sits on the letter before it.
#[must_use]
pub fn is_mark(c: char) -> bool {
    is_haraka(c) || MORE_MARKS.iter().any(|r| r.contains(&c))
}

/// Starts a mark's name, a translation key such as `mark.fatha`.
pub const MARK_PREFIX: &str = "mark.";

/// Each haraka with its name's id after `MARK_PREFIX`, so readers can say a mark they cannot say bare.
pub const HARAKA_NAMES: [(char, &str); 8] = [
    ('\u{064B}', "fathatan"),
    ('\u{064C}', "dammatan"),
    ('\u{064D}', "kasratan"),
    ('\u{064E}', "fatha"),
    ('\u{064F}', "damma"),
    ('\u{0650}', "kasra"),
    ('\u{0651}', "shadda"),
    ('\u{0652}', "sukun"),
];

/// The names of the marks `s` holds, by translation key; none unless `s` is only marks with a name.
#[must_use]
pub fn mark_names(s: &str) -> Vec<String> {
    let name = |c: char| {
        HARAKA_NAMES
            .iter()
            .find(|&&(h, _)| h == c)
            .map(|&(_, id)| id)
    };
    let ids: Option<Vec<&str>> = s.chars().map(name).collect();
    ids.unwrap_or_default()
        .into_iter()
        .map(|id| format!("{MARK_PREFIX}{id}"))
        .collect()
}

/// True when `s` starts with a mark, which has no letter before it, so it is drawn on a dotted circle.
pub(super) fn on_circle(s: &str) -> bool {
    s.chars().next().is_some_and(is_mark)
}

/// `s` as drawn: marks with no letter before them, one or more, get a dotted circle to sit on.
#[must_use]
pub fn shown(s: &str) -> String {
    if on_circle(s) {
        format!("{DOTTED_CIRCLE}{s}")
    } else {
        s.to_string()
    }
}
