//! Whether the system named the box with the focus, and when it is asked again after it did not: a few times by itself,
//! each after the wait `looks.toml` names, then once after each letter or click.

use kx_module_api::Mono;
use serde::Deserialize;
use std::sync::LazyLock;
use std::time::Duration;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("looks.toml");

/// The table as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    again_ms: Vec<u32>,
}

/// The waits, read once; empty only if the compiled-in table did not parse, which its test rules out.
static GAPS: LazyLock<Vec<Duration>> = LazyLock::new(|| {
    let table = toml::from_str::<Table>(TABLE).ok();
    let waits = table.map_or_default(|t| t.again_ms);
    waits
        .into_iter()
        .map(|ms| Duration::from_millis(ms.into()))
        .collect()
});

/// The wait before each look the watch makes by itself after a miss, in order.
pub(super) fn gaps() -> &'static [Duration] {
    &GAPS
}

/// Whether the last look named the box with the focus.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Sight {
    /// It did, or no look was made yet, so none is due.
    Named,
    /// The last `misses` looks got no answer; the next is due at `due`, or only after a letter or a click.
    Missed { misses: usize, due: Option<Mono> },
}

impl Sight {
    /// After a miss at `now` that followed `before` others: the next look comes after its wait in `gaps`, while one is
    /// left. An event's miss follows none, so its box gets the later waits too; a look that is coming keeps its time, so no
    /// event pushes it back.
    pub(super) fn missed(self, before: usize, gaps: &[Duration], now: Mono) -> Self {
        let coming = match self {
            Self::Missed { due, .. } if before == 0 => due,
            _ => None,
        };
        let next = || gaps.get(before).map(|gap| now.saturating_add(*gap));
        Self::Missed {
            misses: before.saturating_add(1),
            due: coming.or_else(next),
        }
    }

    /// How long until the next look is due; `None` while none is.
    pub(super) fn wait(self, now: Mono) -> Option<Duration> {
        match self {
            Self::Named => None,
            Self::Missed { due, .. } => due.map(|at| at.saturating_since(now)),
        }
    }

    /// The misses behind a look that is due at `now`; `None` when none is due yet.
    pub(super) fn due(self, now: Mono) -> Option<usize> {
        match self {
            Self::Missed {
                misses,
                due: Some(at),
            } if at <= now => Some(misses),
            _ => None,
        }
    }

    /// A letter or a click at `now`: makes one look due when the box is unnamed and no look is coming; true when it did.
    /// It comes after the first of `gaps`, so the letter has time to reach the box.
    pub(super) fn nudge(&mut self, gaps: &[Duration], now: Mono) -> bool {
        match self {
            Self::Missed { due, .. } if due.is_none() => {
                let gap = gaps.first().copied().unwrap_or_default();
                *due = Some(now.saturating_add(gap));
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests;
