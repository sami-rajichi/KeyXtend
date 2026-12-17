//! The clipboard's pure rules: the shipped table, what a copy is read from, what ours offers and transfers in pieces.

mod offer;
mod send;
mod targets;

use super::{TABLE, Table};

/// The shipped table.
fn table() -> &'static Table {
    TABLE.as_ref().expect("clip.toml reads")
}

#[test]
fn the_shipped_table_reads_and_holds_usable_limits() {
    let t = table();
    assert!(t.limits.reply_ms > 0 && t.limits.piece > 0 && t.limits.sends > 0);
    assert!(t.marks.own_bytes >= 16, "a token no one guesses");
    assert!(t.app.name_chars > 0);
}
