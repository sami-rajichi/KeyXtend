//! The Settings entry in the Start menu: its name in each language, and the one an install in another language left.

use std::fmt::Write as _;

use super::{inno, quoted};
use crate::dist::facts::Facts;

/// The custom message that names the Settings entry.
const SETTINGS_NAME: &str = "SettingsName";
/// What a message takes for a literal percent.
const PERCENT: char = '%';
/// Where the script puts its Start-menu entries, and what Windows adds to an entry's name.
const MENU: &str = "{autoprograms}";
const LINK: &str = "lnk";

/// `[CustomMessages]`: the Settings entry's name in each language; a `%` is refused, as messages read it.
pub(super) fn names(out: &mut String, facts: &Facts) -> Result<(), String> {
    let _ = writeln!(out, "\n[CustomMessages]");
    for (lang, name) in &facts.settings_names {
        if name.contains(PERCENT) || name.contains('\n') {
            return Err(format!(
                "the Settings title in {lang} holds a % or a line break"
            ));
        }
        let _ = writeln!(out, "{lang}.{SETTINGS_NAME}={name}");
    }
    Ok(())
}

/// `[InstallDelete]`: each language's Settings entry goes when the install speaks another one, whose name differs.
pub(super) fn stale(out: &mut String, facts: &Facts) {
    let _ = writeln!(out, "\n[InstallDelete]");
    for (_, name) in &facts.settings_names {
        let others = facts.settings_names.iter().filter(|(_, n)| n != name);
        let others: Vec<&str> = others.map(|(lang, _)| lang.as_str()).collect();
        if others.is_empty() {
            continue;
        }
        let link = quoted(&format!("{MENU}\\{}.{LINK}", inno(name)));
        let _ = writeln!(
            out,
            "Type: files; Name: {link}; Languages: {}",
            others.join(" ")
        );
    }
}
