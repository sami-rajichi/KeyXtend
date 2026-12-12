//! Our own hidden copy (ADR-0073): each hidden write puts the table's `own` format first, holding a token read from the
//! system's random source once per run, and the watch tells any copy that holds it as ours. The token is never logged.

use std::sync::LazyLock;

#[cfg(windows)]
use super::Table;
use super::marks::OFF;
#[cfg(windows)]
use super::open::{self, Open};

/// This run's token; `None` when the table does not parse or the system gives no random bytes, so our copies then
/// read as marked, as before the token.
static TOKEN: LazyLock<Option<Vec<u8>>> =
    LazyLock::new(|| super::table().ok().and_then(|t| fresh(t.own_bytes)));

/// A fresh token of `len` random bytes; `None`, logged by its error alone, when the system gives none.
pub(crate) fn fresh(len: usize) -> Option<Vec<u8>> {
    let mut token = vec![0; len];
    match getrandom::fill(&mut token) {
        Ok(()) => Some(token),
        Err(error) => {
            tracing::warn!(%error, "no clipboard token was made, so our own copies read as marked");
            None
        }
    }
}

/// This run's token, the same for the whole run.
pub(crate) fn token() -> Option<&'static [u8]> {
    TOKEN.as_deref()
}

/// The token a write carries: this run's on a `hidden` write (`write` or `write_lent`), none on a kept one or when the
/// run has none.
pub(crate) fn token_for(hidden: bool) -> Option<&'static [u8]> {
    hidden.then(token).flatten()
}

/// What a write sets before its parts, in order, with the bytes: on a `hidden` write this run's token in `own` first,
/// so a write cut short after it is still told as ours, then each of `marks` turned off.
pub(crate) fn heads(own: &str, hidden: bool, marks: Vec<String>) -> Vec<(String, &'static [u8])> {
    let token = token_for(hidden).map(|t| (own.to_owned(), t));
    let marks = marks.into_iter().map(|name| (name, OFF));
    token.into_iter().chain(marks).collect()
}

/// How the watch tells a copy our markers or token keep unread.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Kept {
    /// It holds this run's token.
    Ours,
    /// It holds a number marker alone.
    Marked,
}

/// A copy holding this run's `token` is ours, markers or not, so a hidden write cut short before its markers is ours
/// too; one `marked` without it is marked; `None` for neither.
pub(crate) const fn kept(token: bool, marked: bool) -> Option<Kept> {
    match (token, marked) {
        (true, _) => Some(Kept::Ours),
        (false, true) => Some(Kept::Marked),
        (false, false) => None,
    }
}

/// Whether `held`, our format's bytes on the clipboard, start with `token`, as the clipboard's memory may run past it;
/// an empty token is never ours.
pub(crate) fn carries(held: &[u8], token: &[u8]) -> bool {
    !token.is_empty() && held.get(..token.len()) == Some(token)
}

/// Our format's id and this run's token, as the watch checks each copy for them.
#[cfg(windows)]
pub(crate) struct Own {
    id: u32,
    token: &'static [u8],
}

#[cfg(windows)]
impl Own {
    /// The shipped format and this run's token; `None` with no token, or when Windows will not register the format.
    pub(crate) fn shipped(table: &Table) -> Option<Self> {
        let token = token()?;
        let id = open::format_id(&table.own).ok()?;
        Some(Self { id, token })
    }

    /// Whether the open clipboard holds this run's token in our format.
    pub(crate) fn on(&self, open: &Open) -> bool {
        open::with_data(open, self.id, |held| carries(held, self.token)).unwrap_or(false)
    }
}
