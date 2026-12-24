//! The arguments of `cargo xtask site`.

use super::{UsageError, check, is_path};
use crate::site::{Action, Browse};

/// What opens the test page in a browser, by its name.
const BROWSE: [(&str, Browse); 4] = [
    ("test", Browse::Test),
    ("stills", Browse::Stills),
    ("speed", Browse::Speed),
    ("stand-ins", Browse::StandIns),
];

/// The part of the usage line for the test page, after the subcommand's name `sub`.
pub(super) fn form(sub: &str) -> String {
    let names = BROWSE.map(|(name, _)| name).join("|");
    format!("{sub} {names} [<room>]")
}

/// Parses what follows `site`: nothing, the check flag, or what to do with the test page and the rooms to do it in.
pub(super) fn parse(rest: &[String]) -> Result<Action, UsageError> {
    let named = |name: &String| BROWSE.iter().find(|(n, _)| n == name).map(|(_, b)| *b);
    match rest {
        [name] if let Some(what) = named(name) => Ok(Action::Browse(what, String::new())),
        [name, room] if is_path(room) => {
            let what = named(name).ok_or(UsageError)?;
            Ok(Action::Browse(what, room.clone()))
        }
        _ => check(rest).map(|check| if check { Action::Check } else { Action::Make }),
    }
}
