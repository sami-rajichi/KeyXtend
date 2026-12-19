//! The clipboard's pure rules: the shipped table, what a copy is read from, what ours offers and transfers in pieces.

#[cfg(target_os = "linux")]
mod live;
mod mimes;
mod offer;
mod send;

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
    let w = &t.wayland;
    assert!(
        w.seat >= 1 && w.manager >= 1 && w.most_mimes > 0,
        "versions we speak, and room for a copy's names"
    );
}

#[test]
fn a_target_the_server_will_not_name_gives_no_formats() {
    let t = &table().targets;
    assert!(t.formats(|_| Some(1)).is_some());
    assert!(t.formats(|n| (n != "text/html").then_some(1)).is_none());
}
