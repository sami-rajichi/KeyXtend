//! uiAccess, the right to stay above every window and to reach administrator ones: whether this process has it, and how
//! a finished program comes to ask for it (`switch`, over the file's parts in `pe`).

pub mod pe;
pub mod switch;
#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use win::{active, check};

#[cfg(test)]
pub(crate) mod tests;
