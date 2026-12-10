//! `g8 lang`'s switches: the languages in turn, round and round, each switch through G8's own target-window and read
//! after it settles.

use kx_module_api::ports::LayoutId;
use serde::Serialize;

use super::Own;
use crate::proc::Memory;

/// One planned switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Switch {
    /// Its number, from 1.
    pub at: usize,
    /// The language it switches to, as an index into `[g8_lang] langs`.
    pub lang: usize,
    /// Whether it is the first switch to that language.
    pub first: bool,
}

/// What one switch read.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Switched {
    /// The switch.
    pub at: usize,
    /// Its language, as an index into `[g8_lang] langs`.
    pub lang: usize,
    /// Memory after it settled; the keyboard's layout is checked only after the measured steps (`check`).
    pub memory: Memory,
}

/// `switches` switches through `langs` languages in turn, the first to each marked; none without languages.
pub fn plan(langs: usize, switches: usize) -> Vec<Switch> {
    if langs == 0 {
        return Vec::new();
    }
    (0..switches)
        .map(|i| Switch {
            at: i + 1,
            lang: i % langs,
            first: i < langs,
        })
        .collect()
}

/// The step name of switch `at` in readings and errors.
pub fn step(at: usize) -> String {
    format!("switch {at}")
}

/// Runs `plan` through `w`, asking it for each switch's layout in `ids`, then reading memory with `read`; the first
/// error ends it, naming the switch.
pub fn rotate<O: Own>(
    own: &O,
    w: &O::Window,
    ids: &[LayoutId],
    plan: &[Switch],
    read: &mut dyn FnMut(&str) -> Result<Memory, String>,
) -> Result<Vec<Switched>, String> {
    let mut got = Vec::with_capacity(plan.len());
    for s in plan {
        let name = step(s.at);
        let id = ids
            .get(s.lang)
            .ok_or_else(|| format!("{name}: no layout"))?;
        let at = |e: String| format!("{name}: {e}");
        own.ask(w, *id).map_err(at)?;
        let memory = read(&name).map_err(at)?;
        got.push(Switched {
            at: s.at,
            lang: s.lang,
            memory,
        });
    }
    Ok(got)
}

#[cfg(test)]
mod tests;
