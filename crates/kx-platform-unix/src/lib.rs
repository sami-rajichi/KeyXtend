//! What the Linux and macOS adapters share (P15): the one running copy, the owner-only folders it trusts, the local
//! calendar, the mapped word packs, the worker's start, the data keys' guard and the scroll run. Each system's own calls
//! sit in small files of their own; the rules are pure and tested everywhere.

// Backstop to the workspace lint: each unsafe block still needs its own scoped allow.
#![deny(unsafe_code)]
#![cfg_attr(
    not(unix),
    allow(
        dead_code,
        reason = "Only the Unix systems make these calls; tests cover the rules everywhere."
    )
)]

pub mod calendar;
pub mod folder;
pub mod instance;
pub mod keyguard;
#[cfg(unix)]
pub mod packs;
pub mod scroll;
pub mod worker;
