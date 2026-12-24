//! Start at sign-in on Windows (ADR-0110): a value under the `Run` key, the installer's for the whole PC or the
//! person's own, and the marks Windows' Startup page keeps, which are only read. The rules work over a `Store`, so
//! tests never touch the registry; the calls are in `win`.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "Only Windows reads the registry; tests cover the rules everywhere."
    )
)]

pub mod entry;
#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use win::Registry;

use entry::{Entry, TABLE, Table};
use kx_platform::absent::NOT_BUILT;
use kx_platform::ui::{SignIn, SignInState, UiError};
use std::path::PathBuf;

/// Whose part of the registry a value is in.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Hive {
    /// The whole PC's, which only an administrator writes.
    Machine,
    /// The person's own.
    User,
}

impl Hive {
    /// Both, the whole PC's first.
    const ALL: [Self; 2] = [Self::Machine, Self::User];
}

/// The registry as the rules use it; a test gives a stand-in. Only the person's own value is ever written.
pub trait Store: Send + Sync {
    /// The text `name` holds under `key` of `hive`; `None` when it is not there, is no text or is longer than `units`.
    ///
    /// # Errors
    /// `Refused` when Windows will not give it.
    fn text(
        &self,
        hive: Hive,
        key: &str,
        name: &str,
        units: usize,
    ) -> Result<Option<String>, UiError>;

    /// The first byte of the bytes `name` holds under `key` of `hive`; `None` when it is not there, holds none or is no
    /// bytes.
    ///
    /// # Errors
    /// `Refused` when Windows will not give it, or when it holds more than `most`.
    fn first(&self, hive: Hive, key: &str, name: &str, most: usize) -> Result<Option<u8>, UiError>;

    /// Sets the person's own `name` under `key` to `text`.
    ///
    /// # Errors
    /// `Refused` when Windows will not keep it.
    fn set(&self, key: &str, name: &str, text: &str) -> Result<(), UiError>;

    /// Deletes the person's own `name` under `key`; none there is no error.
    ///
    /// # Errors
    /// `Refused` when Windows will not delete it.
    fn delete(&self, key: &str, name: &str) -> Result<(), UiError>;
}

/// The start at sign-in of the program at one path, over the registry `S`.
#[derive(Debug)]
pub struct WinSignIn<S> {
    store: S,
    /// The program's path; none when Windows did not tell it, so nothing is offered.
    program: Option<PathBuf>,
}

impl<S: Store> WinSignIn<S> {
    /// The start at sign-in of `program` over `store`.
    pub const fn new(store: S, program: Option<PathBuf>) -> Self {
        Self { store, program }
    }

    /// The table, the program's path and the entry that starts it; none when one is missing or the path is no plain
    /// text.
    fn ours(&self) -> Option<(&'static Table, &str, Entry)> {
        let program = self.program.as_deref()?.to_str()?;
        Some((TABLE.as_ref()?, program, entry::of(program)?))
    }

    /// As `ours`, for a call that needs it.
    fn needed(&self) -> Result<(&'static Table, &str, Entry), UiError> {
        self.ours().ok_or(UiError::Refused(NOT_BUILT))
    }

    /// How the entry in `hive` starts `program`, as `Table::flagged` tells.
    fn starts(&self, hive: Hive, t: &Table, program: &str) -> Result<Option<bool>, UiError> {
        let units = t.limits.units;
        let text = self.store.text(hive, &t.keys.run, &t.value, units)?;
        Ok(text.and_then(|held| t.flagged(&held, program)))
    }

    /// True when the Startup page turned the entry in `hive` off, as the mark in the same hive says; the other hive's
    /// mark is of its own entry.
    fn off(&self, hive: Hive, t: &Table) -> Result<bool, UiError> {
        let most = t.limits.mark_bytes;
        let first = self.store.first(hive, &t.keys.marks, &t.value, most)?;
        Ok(first.is_some_and(|b| b & t.limits.off_bit != 0))
    }
}

impl<S: Store> SignIn for WinSignIn<S> {
    fn offered(&self) -> bool {
        self.ours().is_some()
    }

    /// The entry that most starts this copy speaks: one without the flag, then one with it, then one turned off.
    fn state(&self) -> Result<SignInState, UiError> {
        let (t, program, _) = self.needed()?;
        let mut held = Vec::new();
        for hive in Hive::ALL {
            let Some(flagged) = self.starts(hive, t, program)? else {
                continue;
            };
            held.push(if self.off(hive, t)? {
                SignInState::TurnedOff
            } else if flagged {
                SignInState::Starts
            } else {
                SignInState::Always
            });
        }
        let order = [
            SignInState::Always,
            SignInState::Starts,
            SignInState::TurnedOff,
        ];
        Ok(order
            .into_iter()
            .find(|s| held.contains(s))
            .unwrap_or_default())
    }

    fn add(&self) -> Result<(), UiError> {
        let (t, _, entry) = self.needed()?;
        if entry.command.encode_utf16().count() >= t.limits.units {
            return Err(UiError::Refused(NOT_BUILT));
        }
        self.store.set(&entry.key, &entry.value, &entry.command)
    }

    /// An entry the person turned off stays, as it holds that choice; one whose mark Windows will not give goes.
    fn remove(&self) -> Result<(), UiError> {
        let (t, program, entry) = self.needed()?;
        let ours = self.starts(Hive::User, t, program)?.is_some();
        if ours && self.off(Hive::User, t) != Ok(true) {
            self.store.delete(&entry.key, &entry.value)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
