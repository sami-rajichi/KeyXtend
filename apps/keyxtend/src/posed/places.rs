//! Where a backup may live, made up: the picture tool's own two, which nothing is ever written to, so no drive or folder
//! of the PC shows and none is touched.

use super::made::Made;
use super::pose::Poses;
use kx_module_api::Redacted;
use kx_module_api::ports::{Found, Place, PlaceError, PlaceKind, PlaceState, Places};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The posed places.
pub struct PosedPlaces(pub Arc<Poses>);

/// `made` as the backup knows places; a path is a number that leads nowhere.
pub fn placed(made: &[(PlaceKind, String)]) -> Vec<Place> {
    let each = made.iter().enumerate().map(|(n, (kind, name))| Place {
        kind: *kind,
        name: Redacted::new(name.clone()),
        path: Redacted::new(PathBuf::from(n.to_string())),
    });
    each.collect()
}

impl Places for PosedPlaces {
    fn suggested(&self) -> Vec<Place> {
        let Made { places, .. } = self.0.now().made;
        placed(&places)
    }

    fn folders(&self, _: Option<&Path>) -> Result<Vec<Place>, PlaceError> {
        Err(PlaceError::Missing)
    }

    fn files(&self, _: &Path, _: &str) -> Result<Vec<Place>, PlaceError> {
        Err(PlaceError::Missing)
    }

    fn find(&self) -> Vec<Found> {
        Vec::new()
    }

    fn modified(&self, _: &Path) -> Option<i64> {
        None
    }

    fn read(&self, _: &Path, _: u64) -> Result<Redacted<Vec<u8>>, PlaceError> {
        Err(PlaceError::Missing)
    }

    fn write(&self, _: &Path, _: &[u8]) -> Result<(), PlaceError> {
        Err(PlaceError::Refused)
    }

    fn state(&self, _: &Path, _: u64) -> PlaceState {
        PlaceState::Ready
    }
}
