//! The actor over the fakes: nothing before a yes (`consent`), one look a week (`week`), also on a PC that sleeps each
//! night (`nights`), what a look tells (`found`), the Look now button (`by_hand`) and its log lines (`logs`); `rig`
//! drives it without a thread or a sleep.

#![allow(
    clippy::unwrap_used,
    reason = "these tests and their rig fail the test on a failed setup"
)]

mod by_hand;
mod consent;
mod found;
mod logs;
mod nights;
mod rig;
mod week;
