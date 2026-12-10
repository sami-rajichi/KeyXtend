//! The shipped Persian pack: its keys hold ZWNJ, so its fold keeps it until the pack is rebuilt (`docs/items/P7.md`).

use std::path::Path;

use super::super::*;
use kx_module_api::text::fold;

/// The shipped Persian pack, from this crate.
const FA_PACK: &str = "../../assets/words/fa.kxw";
/// Persian "becomes", written with ZWNJ after its prefix می, as the pack keeps it.
const BECOMES: &str = "می\u{200c}شود";

/// True when the words whose keys start with folded `prefix` include one spelt `word`.
fn found(pack: &Pack<'_>, prefix: &str, word: &str) -> bool {
    let span = pack.span(&fold(prefix, pack.casing()));
    span.into_iter().any(|id| pack.spelling(id) == word)
}

#[test]
fn a_packed_persian_word_with_zwnj_is_found_by_its_joined_prefixes_and_keeps_its_joiner() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FA_PACK);
    let bytes = std::fs::read(path).expect("the shipped Persian pack");
    let pack = Pack::parse(&bytes).expect("a sound pack");
    assert_eq!(pack.iso(), "fa");
    let run = pack.run(&fold(BECOMES, pack.casing()));
    assert!(run.into_iter().any(|id| pack.spelling(id) == BECOMES));
    for prefix in ["می\u{200c}", "می\u{200c}ش", "می\u{200c}شو"] {
        assert!(found(&pack, prefix, BECOMES), "{prefix:?}");
    }
}
