//! Our own hidden copy (ADR-0073): this run's token is the table's length of fresh random bytes, the same for the whole
//! run, and only a format holding it counts as ours; a hidden write carries it and a kept one none.

use super::super::marks::OFF;
use super::super::own::{heads, token, token_for};
use super::*;
use kx_platform::clip::{Kept, carries, fresh, kept};

#[test]
fn the_shipped_table_names_our_own_format_and_the_tokens_length() {
    let t = Table::parse(TABLE).unwrap();
    assert!(!t.own.trim().is_empty());
    assert!(!t.marks().has(&t.own), "our format is no marker");
    assert!(t.own_bytes > 0);
}

#[test]
fn a_fresh_token_is_its_length_of_random_bytes() {
    let len = table().unwrap().own_bytes;
    let (a, b) = (fresh(len).unwrap(), fresh(len).unwrap());
    assert_eq!((a.len(), b.len()), (len, len));
    assert!(a != b, "a new run gets a new token");
}

#[test]
fn this_runs_token_stays_the_same_and_has_the_tables_length() {
    let first = token().unwrap();
    assert_eq!(first.len(), table().unwrap().own_bytes);
    assert!(token() == Some(first), "the same token all run");
}

#[test]
fn only_this_runs_token_counts_as_ours() {
    let ours = [7_u8; 16];
    let mut slack = ours.to_vec();
    slack.extend([0; 8]);
    assert!(carries(&ours, &ours));
    assert!(
        carries(&slack, &ours),
        "the clipboard's memory may run past it"
    );
    let mut other = ours;
    other[15] = 8;
    assert!(!carries(&other, &ours), "another run's token");
    assert!(!carries(&ours[..15], &ours), "a token cut short");
    assert!(!carries(&[], &ours));
    assert!(!carries(&ours, &[]), "no token is never ours");
}

#[test]
fn a_hidden_write_carries_this_runs_token_and_a_kept_one_none() {
    // `assert!` alone, so a failure never prints the token.
    assert!(token().is_some());
    assert!(token_for(true) == token(), "write and write_lent");
    assert!(token_for(false).is_none(), "write_kept");
}

#[test]
fn a_hidden_write_puts_this_runs_token_before_its_markers() {
    let marks = vec!["mark".to_owned(), "cloud".to_owned()];
    let first = heads("own", true, marks);
    let names: Vec<&str> = first.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        ["own", "mark", "cloud"],
        "a write cut short is still ours"
    );
    // `assert!` alone, so a failure never prints the token.
    assert!(matches!(token(), Some(t) if t == first[0].1), "the token");
    assert!(first[1..].iter().all(|(_, b)| *b == OFF), "each marker off");
    assert!(
        heads("own", false, Vec::new()).is_empty(),
        "a kept write sets none"
    );
}

#[test]
fn a_copy_with_this_runs_token_is_ours_with_or_without_markers() {
    assert_eq!(kept(true, true), Some(Kept::Ours));
    assert_eq!(
        kept(true, false),
        Some(Kept::Ours),
        "cut short before its markers"
    );
    assert_eq!(kept(false, true), Some(Kept::Marked));
    assert_eq!(kept(false, false), None);
}
