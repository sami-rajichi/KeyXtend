//! This run's clipboard token (ADR-0073): random bytes from the system's source, never logged.

/// A fresh token of `len` random bytes; `None`, logged by its error alone, when the system gives none.
#[must_use]
pub fn fresh(len: usize) -> Option<Vec<u8>> {
    let mut token = vec![0; len];
    match getrandom::fill(&mut token) {
        Ok(()) => Some(token),
        Err(error) => {
            tracing::warn!(%error, "no clipboard token was made, so our own copies read as marked");
            None
        }
    }
}
