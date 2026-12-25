//! The helper's table (`sign.toml`, ADR-0115): its switch, its files, the key's size, the certificate it makes and the
//! codes it ends with. Compiled in, so nothing is read from the disk.

use serde::Deserialize;
use std::sync::LazyLock;

/// The table's text.
const TEXT: &str = include_str!("../sign.toml");
/// What starts each switch word.
const SWITCH: &str = "--";
/// The smallest key the table may ask for, as NIST counts RSA safe past 2030.
const LEAST_BITS: u32 = 3072;
/// The code of a helper that did not start, as its table did not read or its libraries were not pinned.
pub const NOT_STARTED: u8 = 1;
/// The code Rust ends a program with after an uncaught stop.
pub const RUST_STOP: u8 = 101;

/// The shipped table; `None` when it does not read or check, which a test rules out.
pub static TABLE: LazyLock<Option<Table>> =
    LazyLock::new(|| Table::read(TEXT).ok().filter(Table::sound));

/// The table (`sign.toml`).
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// The one switch's two words.
    pub switch: Switch,
    /// The program and its copy, by name in the helper's folder.
    pub files: Files,
    /// The key.
    pub key: KeyTable,
    /// The certificate.
    pub certificate: CertTable,
    /// The codes the helper ends with.
    pub codes: Codes,
}

/// The switch's words.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    /// Sign with full powers.
    pub sign: String,
    /// Remove what any run added.
    pub remove: String,
}

/// The files beside the helper.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Files {
    /// The program it signs.
    pub program: String,
    /// The copy it signs, which then takes the program's place.
    pub copy: String,
    /// The most bytes of the program it reads.
    pub most_bytes: u64,
}

/// The key.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct KeyTable {
    /// The RSA key's size.
    pub bits: u32,
}

/// The certificate.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CertTable {
    /// Its name, as an X.500 text.
    pub subject: String,
    /// The mark beside it in the trusted list.
    pub mark: String,
    /// Years it is valid before it is made.
    pub years_before: u16,
    /// Years it is valid after it is made.
    pub years_after: u16,
}

/// The codes the helper ends with, one for each outcome.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Codes {
    /// All went well.
    pub done: u8,
    /// No switch, two, or one it does not know.
    pub usage: u8,
    /// It does not run as an administrator.
    pub admin: u8,
    /// Its folder is not in Program Files.
    pub folder: u8,
    /// No program beside it.
    pub missing: u8,
    /// The program runs, so the keyboard must be closed.
    pub in_use: u8,
    /// The program is not ours as built, is signed, or asks for uiAccess already.
    pub refused: u8,
    /// The key or the certificate was not made.
    pub key: u8,
    /// The trusted list refused a change.
    pub trust: u8,
    /// The copy was not written, or did not take the program's place.
    pub copy: u8,
    /// The copy was not signed.
    pub sign: u8,
    /// The signature did not check as Windows checks it.
    pub check: u8,
    /// An unexpected stop.
    pub stop: u8,
}

impl Codes {
    /// Every code, done first.
    const fn all(self) -> [u8; 13] {
        [
            self.done,
            self.usage,
            self.admin,
            self.folder,
            self.missing,
            self.in_use,
            self.refused,
            self.key,
            self.trust,
            self.copy,
            self.sign,
            self.check,
            self.stop,
        ]
    }
}

impl Table {
    /// The table in `text`.
    ///
    /// # Errors
    /// Why it does not read.
    pub fn read(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// True when it can serve: two switch words, plain file names and a read limit, a key that is large enough, a
    /// lifetime on both sides, and one code for each outcome, none of them reserved.
    #[must_use]
    pub fn sound(&self) -> bool {
        let (s, f, c) = (&self.switch, &self.files, &self.certificate);
        let words = [&s.sign, &s.remove].iter().all(|w| word(w)) && s.sign != s.remove;
        let names = [&f.program, &f.copy].iter().all(|n| plain(n)) && f.program != f.copy;
        let names = names && f.most_bytes > 0;
        let cert = !c.subject.trim().is_empty() && !c.mark.trim().is_empty();
        let years = c.years_before > 0 && c.years_after > 0;
        words && names && cert && years && self.key.bits >= LEAST_BITS && distinct(self.codes)
    }
}

/// True for a switch word: its start, then letters.
fn word(w: &str) -> bool {
    let rest = w.strip_prefix(SWITCH).unwrap_or_default();
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_lowercase())
}

/// True for a file name with no folder, no link to one above and no stream.
fn plain(name: &str) -> bool {
    let bad = ['/', '\\', ':', '\0'];
    !name.trim().is_empty() && !name.contains(bad) && !name.starts_with('.')
}

/// True when every code differs, done is 0 and none is `NOT_STARTED` or `RUST_STOP`.
fn distinct(codes: Codes) -> bool {
    let all = codes.all();
    let mut seen = all.to_vec();
    seen.sort_unstable();
    seen.dedup();
    let reserved = [NOT_STARTED, RUST_STOP].iter().any(|r| all.contains(r));
    seen.len() == all.len() && codes.done == 0 && !reserved
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped table, checked.
    fn shipped() -> Table {
        Table::read(TEXT).unwrap()
    }

    #[test]
    fn the_shipped_table_reads_and_serves() {
        let t = TABLE.clone().expect("the shipped table reads and serves");
        assert_eq!(t, shipped());
        assert!(
            t.codes.all()[1..].iter().all(|c| *c > NOT_STARTED),
            "done alone is 0"
        );
    }

    /// A removal and an update find an older install's certificate by these two alone.
    #[test]
    fn the_certificates_name_and_mark_never_change() {
        let c = shipped().certificate;
        assert_eq!(c.subject, "CN=KeyXtend on this PC");
        assert_eq!(c.mark, "KeyXtend on this PC");
    }

    #[test]
    fn a_table_with_an_unknown_line_does_not_read() {
        assert!(Table::read(&format!("{TEXT}\nextra = 1\n")).is_err());
        let inner = TEXT.replace("[key]\n", "[key]\nkind = \"DSA\"\n");
        assert!(Table::read(&inner).is_err());
    }

    #[test]
    fn a_table_that_cannot_serve_is_refused() {
        let broken: [fn(&mut Table); 11] = [
            |t| t.switch.remove.clone_from(&t.switch.sign),
            |t| t.switch.sign = "sign".into(),
            |t| t.files.copy = r"..\keyxtend.exe".into(),
            |t| t.files.copy.clone_from(&t.files.program),
            |t| t.files.most_bytes = 0,
            |t| t.key.bits = 2048,
            |t| t.certificate.years_after = 0,
            |t| t.certificate.mark = " ".into(),
            |t| t.codes.stop = t.codes.check,
            |t| t.codes.usage = NOT_STARTED,
            |t| t.codes.stop = RUST_STOP,
        ];
        for (n, change) in broken.iter().enumerate() {
            let mut t = shipped();
            change(&mut t);
            assert!(!t.sound(), "change {n}");
        }
    }
}
