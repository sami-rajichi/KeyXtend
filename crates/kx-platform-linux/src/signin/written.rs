//! The desktop entry the app writes, and its package brings (ADR-0110), from the table's text. `cargo xtask dist deb`
//! takes this file in by its path, so both write one entry.

use kx_platform::ui::SIGN_IN_FLAG;
use std::collections::BTreeMap;

/// What stands for the command, for the program and for how the entry shows, in the table's entry.
const EXEC: &str = "{exec}";
const PROGRAM: &str = "{program}";
const SHOWN: &str = "{shown}";
/// The menu entry, whose name, texts and icon this one shows too.
const MENU: &str = include_str!("../../../../packaging/linux/keyxtend.desktop");

/// The entry `text` with our command for `program`, `program` itself, which desktops look for first and skip the entry
/// without, and the menu entry's lines that `shown` names.
pub(crate) fn entry(text: &str, shown: &BTreeMap<String, String>, program: &str) -> String {
    text.replace(SHOWN, &lines(shown))
        .replace(PROGRAM, &value(program))
        .replace(EXEC, &command(program))
}

/// For each key of `shown`, the menu entry's lines of the key it names, in every language, under its own name.
fn lines(shown: &BTreeMap<String, String>) -> String {
    let under = |(key, menu): (&String, &String)| -> Vec<String> {
        let rest = MENU.lines().filter_map(|l| l.strip_prefix(menu.as_str()));
        let rest = rest.filter(|r| r.starts_with(['=', '[']));
        rest.map(|r| format!("{key}{r}")).collect()
    };
    shown.iter().flat_map(under).collect::<Vec<_>>().join("\n")
}

/// The command's text that starts `program` with our flag: the program quoted as an argument, then escaped as a value.
pub(crate) fn command(program: &str) -> String {
    let mut quoted = String::from("\"");
    for c in program.chars() {
        match c {
            '"' | '`' | '$' | '\\' => quoted.extend(['\\', c]),
            '%' => quoted.push_str("%%"),
            c => quoted.push(c),
        }
    }
    format!("{}\" {SIGN_IN_FLAG}", value(&quoted))
}

/// `text` escaped as an entry's value, whose one special character is the backslash.
fn value(text: &str) -> String {
    text.replace('\\', r"\\")
}
