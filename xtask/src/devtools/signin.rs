//! The whole PC's start at sign-in of a test install (ADR-0110), as the installer writes it. The Windows adapter's own
//! file gives the entry, taken in by its path, as the build tool depends on no adapter (tidy rule D2).

use super::{DevError, paths, script};
use std::path::Path;

#[allow(
    dead_code,
    reason = "The adapter also reads entries; an install and the installer only write one."
)]
#[path = "../../../crates/kx-platform-windows/src/signin/entry.rs"]
#[rustfmt::skip]
pub(crate) mod entry;

/// The key of the marks Windows' Startup page keeps beside each entry, from the adapter's table.
pub(crate) fn marks() -> Option<String> {
    entry::TABLE.as_ref().map(|t| t.keys.marks.clone())
}

/// Why no entry could be made.
const UNREAD: &str = "the Windows adapter's sign-in table does not read";

/// The admin script's parameters for an install's start at sign-in: an entry for `app`, or none, which takes the
/// install's old one away.
pub(crate) fn params(app: Option<&Path>) -> Result<Vec<(&'static str, String)>, DevError> {
    let program = app.map_or_default(paths::text);
    let entry = entry::of(&program).ok_or_else(|| DevError::Config(UNREAD.to_owned()))?;
    let mut params = vec![
        (script::RUN_KEY, entry.key),
        (script::RUN_VALUE, entry.value),
    ];
    if app.is_some() {
        params.push((script::RUN_COMMAND, entry.command));
    }
    Ok(params)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_gets_the_installers_entry() {
        let exe = r"C:\Program Files\KeyXtend-dev\keyxtend\keyxtend.exe";
        let want = [
            ("RunKey", r"Software\Microsoft\Windows\CurrentVersion\Run"),
            ("RunValue", "KeyXtend"),
            ("RunCommand", &format!("\"{exe}\" --sign-in")),
        ];
        let got = params(Some(Path::new(exe))).unwrap();
        assert_eq!(got, want.map(|(n, v)| (n, v.to_owned())));
    }

    #[test]
    fn without_the_app_only_the_names_go() {
        let got = params(None).unwrap();
        let names: Vec<_> = got.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, ["RunKey", "RunValue"]);
    }
}
