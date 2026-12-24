//! Which copies look for new versions (ADR-0111): every one but a development build, to which each release would be
//! news. A copy that a store updates is to leave the look out here too.

use crate::about::VERSION;
use kx_module_api::ports::AppVersion;
use kx_platform::ships::{NEWS, Ships};

/// The version every build has until a release sets one, so it marks a development build.
const UNRELEASED: AppVersion = AppVersion::new(0, 0, 0);

/// The version this copy tells: the one it was built with, or in a copy that is filmed the one its poses give it.
#[must_use]
pub fn version() -> String {
    #[cfg(feature = "gate-input")]
    if let Some(version) = crate::posed::version() {
        return version;
    }
    VERSION.to_owned()
}

/// This copy's version, which a newer one must pass; none when it is not three plain numbers.
#[must_use]
pub fn mine() -> Option<AppVersion> {
    AppVersion::parse(&version())
}

/// True for a copy of version `mine` that a release made; a development build and a version that cannot be compared are
/// none.
#[must_use]
pub fn released(mine: Option<AppVersion>) -> bool {
    mine.is_some_and(|v| v != UNRELEASED)
}

/// `ships` for a copy of version `mine`: without the look, so without its question and its settings rows, where no
/// release made it.
#[must_use]
pub fn offered(ships: Ships, mine: Option<AppVersion>) -> Ships {
    if released(mine) {
        ships
    } else {
        ships.without(NEWS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_development_build_and_an_unclear_version_look_for_nothing() {
        for left_out in [Some(UNRELEASED), None] {
            let ships = offered(Ships::every(), left_out);
            assert_eq!(ships, Ships::every().without(NEWS), "{left_out:?}");
        }
    }

    #[test]
    fn a_released_copy_looks() {
        for version in [AppVersion::new(0, 9, 9), AppVersion::new(1, 0, 0)] {
            assert!(offered(Ships::every(), Some(version)).offers(NEWS));
        }
    }

    #[test]
    fn this_build_names_a_version_that_can_be_compared() {
        assert!(mine().is_some());
    }
}
