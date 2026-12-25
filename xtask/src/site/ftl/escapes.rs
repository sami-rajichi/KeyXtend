//! Finds each escape cut short in a quoted text, before the parser: `fluent-syntax` 0.12 cuts the file one byte after
//! such an escape to tell of it, and panics when an accented or Arabic letter stands there.

use std::borrow::Cow;

use super::is_name;

/// What starts an escape, and each kind with how many hex digits it needs.
const START: u8 = b'\\';
const KINDS: [(u8, usize); 2] = [(b'u', 4), (b'U', 6)];
/// What stands for the start of an escape cut short, so the parser reads the rest of the file.
const MENDED: &str = "?";
/// What starts a note's line, and what follows an entry's name.
const NOTE: char = '#';
const IS: char = '=';

/// An escape cut short: where it starts, and why it does not read.
pub(super) type Cut = (usize, String);

/// `body` as the parser may read it, byte for byte as long, and each escape cut short in a quoted text.
pub(super) fn mend(body: &str) -> (Cow<'_, str>, Vec<Cut>) {
    let mut reader = Reader::default();
    let mut from = 0;
    for line in body.split_inclusive('\n') {
        reader.line(line, from);
        from += line.len();
    }
    let mut mended = Cow::Borrowed(body);
    for &(at, _) in &reader.cut {
        mended.to_mut().replace_range(at..=at, MENDED);
    }
    (mended, reader.cut)
}

/// What a place in curly brackets holds at hand: an expression, where quotes start a text, or the words of a choice's
/// line, where they are only signs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Expression,
    Words,
}

/// The places open at hand, each inside the one before, and what was found so far.
#[derive(Default)]
struct Reader {
    open: Vec<Place>,
    cut: Vec<Cut>,
}

impl Reader {
    /// Reads `line`, which starts at byte `from` of the file.
    fn line(&mut self, line: &str, from: usize) {
        // The parser starts anew here also after a fault, which may have left a place open.
        if line.starts_with(NOTE) || starts_entry(line) {
            self.open.clear();
        }
        if line.starts_with(NOTE) {
            return;
        }
        let bytes = line.as_bytes();
        let mut at = 0;
        let mut blank = true;
        while let Some(&byte) = bytes.get(at) {
            // One of these at a line's start ends the words of a choice's line.
            if blank && matches!(byte, b'[' | b'*' | b'}') {
                self.turn(Place::Expression);
            }
            blank &= byte == b' ';
            let quotes = self.open.last() == Some(&Place::Expression);
            at += 1;
            match byte {
                b'{' => self.open.push(Place::Expression),
                b'}' if quotes => drop(self.open.pop()),
                b']' if quotes => self.turn(Place::Words),
                b'"' if quotes => at = self.quoted(bytes, at, from),
                _ => {}
            }
        }
    }

    /// Makes the innermost open place one of `kind`.
    fn turn(&mut self, kind: Place) {
        if let Some(last) = self.open.last_mut() {
            *last = kind;
        }
    }

    /// Reads the quoted text that starts at `at` in `line`, and gives where it ends, at the latest with its line.
    fn quoted(&mut self, line: &[u8], mut at: usize, from: usize) -> usize {
        while let Some(&byte) = line.get(at) {
            let start = at;
            at += 1;
            if byte == b'"' {
                break;
            }
            if byte != START {
                continue;
            }
            // Any other escape is one sign long.
            let kind = line.get(at).copied();
            at += 1;
            if let Some((kind, needs)) = KINDS.into_iter().find(|(k, _)| Some(*k) == kind) {
                let digits = line[at..].iter().take(needs);
                let digits = digits.take_while(|b| b.is_ascii_hexdigit()).count();
                at += digits;
                if digits < needs {
                    let why = format!("\\{} needs {needs} hex digits after it", char::from(kind));
                    self.cut.push((from + start, why));
                }
            }
        }
        at
    }
}

/// Whether `line` starts a text or a term, as `name =`.
fn starts_entry(line: &str) -> bool {
    let name = line
        .split_once(IS)
        .map(|(name, _)| name.trim_end_matches(' '));
    name.is_some_and(|name| is_name(name.strip_prefix(super::TERM).unwrap_or(name)))
}
