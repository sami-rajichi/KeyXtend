//! The news frames' fields and their caps, on the shared field machinery in `crate::wire`.

use crate::limits::MAX_URL_BYTES;
use crate::wire::{FOUR, Spec, TWO};

/// The file's address, within `rules::https`.
pub(crate) const URL: Spec = Spec::new(TWO, 1, MAX_URL_BYTES);
/// A look's fields after its address: the most bytes to read and the stall time.
const TAIL: usize = FOUR + TWO;
/// A look: its address, then its tail.
pub(crate) const LOOK_LEAST: usize = URL.least() + TAIL;
pub(crate) const LOOK_MOST: usize = URL.most() + TAIL;
/// A version: its three numbers.
pub(crate) const VERSION_LEN: usize = 3 * TWO;
