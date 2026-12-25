//! The book's names of the shortcuts, which stand in rows as the keyboard shows them in the app's own order.

use std::path::Path;

use toml::{Table, Value};

use super::super::settings::Settings;
use super::LANGS;

const BOARD: &str = include_str!("../../../../crates/kx-mod-keyboard/board.toml");
const PAGES: &str = "keyboard-shortcut_pages";
/// The texts that hold a page's rows, and their attributes from the top row down.
const BLOCKS: [&str; 2] = ["shortcuts-one", "shortcuts-two"];
const ROWS: [&str; 5] = ["one", "two", "three", "four", "five"];
/// What stands before a shortcut's id in a text.
const NAMED: &str = "$app-shortcut-";
/// The language that is read from the right, though the keyboard is the same.
const RIGHT: &str = "ar";

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The ids of the shipped pages, in order.
fn pages() -> Vec<Vec<String>> {
    let owners = crate::site::config::tests::shipped().settings;
    let raw = Settings::new(&root(), &owners).raw(PAGES).unwrap();
    serde_json::from_value(raw).unwrap()
}

/// How many shortcuts each row of the side block has: all its cells but those of the Shortcuts key and the Next key.
fn rows() -> Vec<usize> {
    let board: Table = BOARD.parse().unwrap();
    let number = |v: &Value| usize::try_from(v.as_integer().unwrap()).unwrap();
    let next = board["layer"]["next"].as_array().unwrap();
    let side = board["side"].as_array().unwrap();
    let own = side.iter().find(|k| k["role"].as_str() == Some("layer"));
    let taken = [number(&own.unwrap()["row"]), number(&next[1])];
    let cells = |row| number(&board["side_columns"]) - taken.iter().filter(|t| **t == row).count();
    (1..=number(&next[1])).map(cells).collect()
}

/// The ids that the attribute `row` of `block` names, in the texts `body`.
fn named(body: &str, block: &str, row: &str) -> Vec<String> {
    let (_, rest) = body.split_once(&format!("\n{block} =\n")).unwrap();
    let mut lines = rest.lines().take_while(|l| !l.is_empty());
    let line = lines.find(|l| l.trim_start().starts_with(&format!(".{row} =")));
    let ids = line.unwrap().split(NAMED).skip(1);
    ids.map(|s| s.split(' ').next().unwrap().to_owned())
        .collect()
}

#[test]
fn each_row_of_a_page_names_the_shortcuts_the_keyboard_shows_there() {
    let pages = pages();
    for lang in LANGS {
        let file = root().join(format!("site/text/{lang}.ftl"));
        let body = std::fs::read_to_string(file).unwrap();
        for (page, block) in pages.iter().zip(BLOCKS) {
            let mut left = page.iter();
            for (row, wide) in ROWS.into_iter().zip(rows()) {
                let mut want: Vec<String> = left.by_ref().take(wide).cloned().collect();
                if lang == RIGHT {
                    want.reverse();
                }
                assert_eq!(named(&body, block, row), want, "{lang}: {block}.{row}");
            }
            assert_eq!(left.next(), None, "{block}");
        }
    }
}

#[test]
fn the_last_page_holds_the_keys_f1_to_f12_alone() {
    let pages = pages();
    let keys: Vec<String> = (1..=12).map(|n| format!("f{n}")).collect();
    assert_eq!(pages.get(BLOCKS.len()), Some(&keys));
    assert_eq!(pages.len(), BLOCKS.len() + 1);
}
