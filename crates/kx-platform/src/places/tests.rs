//! The shared places, held to the port over a temp tree on every system: the cloud folders found, the drives, the
//! folder list, finds, capped reads, writes in one step, full and missing places and the data folder refused.

use super::*;
use kx_module_api::Redacted;
use kx_module_api::ports::{Place, PlaceKind, PlaceState, Places, box_file};
use stand::{Stand, boxed, names, plant};
use std::fs;

mod disk;
mod lists;
mod rules;
pub(super) mod stand;
mod suggest;

/// The shipped rules.
fn shipped() -> &'static Rules {
    Rules::shipped().unwrap()
}

/// A place of `kind` named `name` at `path`.
fn place(kind: PlaceKind, name: &str, path: &Path) -> Place {
    Place {
        kind,
        name: Redacted::new(name.to_owned()),
        path: Redacted::new(path.to_path_buf()),
    }
}
