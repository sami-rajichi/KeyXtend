//! The Linux packages' templates: text files of the project with `@name@` for each value.

use std::collections::BTreeMap;
use std::path::Path;

use crate::devtools::paths;

/// What stands on both sides of a value's name.
const MARK: char = '@';
/// What makes that mark the shell's own: `$@` is every word a script or a function was given.
const SHELL: char = '$';

/// Each template name's value.
pub(super) type Values = BTreeMap<&'static str, String>;

/// The template `rel` of the workspace at `root`, with Linux's line ends, or why it did not read.
pub(super) fn template(root: &Path, rel: &str) -> Result<String, String> {
    let file = paths::join_rel(root.to_path_buf(), rel);
    let text =
        std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", paths::text(&file)))?;
    Ok(lines(&text))
}

/// `text` with Linux's line ends, as a checkout on Windows may hold others.
pub(super) fn lines(text: &str) -> String {
    text.replace("\r\n", "\n")
}

/// `template` with each name as its value, which is written as it is; a name without a value is refused, and the shell's
/// `$@` stays.
pub(super) fn fill(template: &str, values: &Values) -> Result<String, String> {
    let (mut out, mut rest) = (String::new(), template);
    while let Some((before, after)) = rest.split_once(MARK) {
        out.push_str(before);
        if before.ends_with(SHELL) {
            out.push(MARK);
            rest = after;
            continue;
        }
        let (name, tail) = after
            .split_once(MARK)
            .ok_or_else(|| format!("a {MARK} without its end"))?;
        let value = values
            .get(name)
            .ok_or_else(|| format!("no value named {name:?}"))?;
        out.push_str(value);
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests;
