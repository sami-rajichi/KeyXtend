//! The writes that wait (ADR-0063 d8): each owner's changes gather until it has been quiet for `[ui] apply_ms`, then go
//! as one write; a write sent to the app shows over the saved values until the app drained it. Times come from the
//! injected clock, so tests never sleep.

use kx_module_api::{ModuleId, Mono};
use std::time::Duration;
use toml::{Table, Value};

/// One owner's changes and when the last one came.
struct Waiting {
    owner: ModuleId,
    values: Table,
    last: Mono,
}

/// The changes that wait for their write, oldest owner first, and the writes sent but not drained yet.
#[derive(Default)]
pub(super) struct Pending {
    waiting: Vec<Waiting>,
    sent: Vec<(ModuleId, Table)>,
}

impl Pending {
    /// Adds `key` = `value` to `owner`'s changes at `now`, which starts its quiet again.
    pub fn put(&mut self, owner: ModuleId, key: String, value: Value, now: Mono) {
        match self.waiting.iter_mut().find(|w| w.owner == owner) {
            Some(w) => {
                w.values.insert(key, value);
                w.last = now;
            }
            None => self.waiting.push(Waiting {
                owner,
                values: Table::from_iter([(key, value)]),
                last: now,
            }),
        }
    }

    /// What shows over `owner`'s saved values: its sent writes in order, then its waiting changes.
    #[must_use]
    pub fn over(&self, owner: ModuleId) -> Table {
        let sent = self
            .sent
            .iter()
            .filter(|(o, _)| *o == owner)
            .map(|(_, v)| v);
        let waiting = self.waiting.iter().filter(|w| w.owner == owner);
        let mut over = Table::new();
        for values in sent.chain(waiting.map(|w| &w.values)) {
            over.extend(values.clone());
        }
        over
    }

    /// The writes due at `now`, one per owner quiet for `quiet`, oldest first; with `all`, every owner's.
    pub fn take(&mut self, now: Mono, quiet: Duration, all: bool) -> Vec<(ModuleId, Table)> {
        let due = |w: &Waiting| all || now.saturating_since(w.last) >= quiet;
        let (taken, kept) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|w| due(w));
        self.waiting = kept;
        taken.into_iter().map(|w| (w.owner, w.values)).collect()
    }

    /// How long until the next write is due at `now`, zero when one is; `None` while nothing waits.
    #[must_use]
    pub fn wait(&self, now: Mono, quiet: Duration) -> Option<Duration> {
        let left = |w: &Waiting| quiet.saturating_sub(now.saturating_since(w.last));
        self.waiting.iter().map(left).min()
    }

    /// `values` went to the app as `owner`'s write; they show until the app drains it.
    pub fn sent(&mut self, owner: ModuleId, values: Table) {
        self.sent.push((owner, values));
    }

    /// True while a write of `owner` sent to the app is not drained.
    #[must_use]
    pub fn out(&self, owner: ModuleId) -> bool {
        self.sent.iter().any(|(o, _)| *o == owner)
    }

    /// The app drained `owner`'s oldest sent write, which it gives back; its saved values show from now on.
    pub fn drained(&mut self, owner: ModuleId) -> Option<Table> {
        let at = self.sent.iter().position(|(o, _)| *o == owner)?;
        Some(self.sent.remove(at).1)
    }
}

#[cfg(test)]
mod tests;
