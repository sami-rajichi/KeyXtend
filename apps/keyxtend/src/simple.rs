//! The simple way (P14, ADR-0108): a copy that runs without the full powers its system could give shows a note once a
//! start, with the installed copy's words or the portable folder's. Linux and macOS give no such powers, so their
//! adapters say it never applies; a build people never get and a run that saves nothing never show it.

use crate::SHIPPED;
use crate::hidden::Run;
use crate::os::{Os, OsPlatform, Powers};
use kx_platform::{DataDir, Platform};
use kx_ui::SimpleWay;

/// The note a copy with `powers` shows, in the words of where its `data` lies; none in a build people never get
/// (`shipped` false), in a run that saves nothing, which could keep no answer, or for a copy with nothing to add.
#[must_use]
pub fn way(powers: Powers, data: &DataDir, run: &Run, shipped: bool) -> Option<SimpleWay> {
    if !shipped || run.is_hidden() || powers != Powers::Simple {
        return None;
    }
    Some(match data {
        DataDir::Installed(_) => SimpleWay::Installed,
        DataDir::Portable(_) => SimpleWay::Portable,
    })
}

/// The note this copy shows in `run`, as the system's adapter `platform` tells its powers and data folder.
#[must_use]
pub fn of(platform: &OsPlatform, run: &Run) -> Option<SimpleWay> {
    way(
        OsPlatform::powers(),
        &platform.dirs().data_dir(),
        run,
        SHIPPED,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Both places a copy keeps its data, with the note each one shows the simple way.
    fn places() -> [(DataDir, SimpleWay); 2] {
        let dir = PathBuf::from("data");
        [
            (DataDir::Installed(dir.clone()), SimpleWay::Installed),
            (DataDir::Portable(dir), SimpleWay::Portable),
        ]
    }

    #[test]
    fn a_shipped_copy_that_saves_shows_the_note_of_its_place_only_the_simple_way() {
        for (data, note) in places() {
            assert_eq!(way(Powers::Simple, &data, &Run::Normal, true), Some(note));
            for powers in [Powers::Full, Powers::Same] {
                assert_eq!(way(powers, &data, &Run::Normal, true), None, "{powers:?}");
            }
        }
    }

    #[test]
    fn a_run_that_saves_nothing_or_a_test_or_gate_build_never_shows_it() {
        let hidden = Run::hidden("Claude".into());
        for (data, _) in places() {
            for powers in [Powers::Simple, Powers::Full, Powers::Same] {
                assert_eq!(way(powers, &data, &hidden, true), None, "hidden");
                assert_eq!(
                    way(powers, &data, &Run::Normal, false),
                    None,
                    "a test build"
                );
            }
        }
    }

    /// `SHIPPED` is false in every debug build, so no test or gate run shows the note by itself.
    #[cfg(debug_assertions)]
    #[test]
    fn a_test_build_is_never_shipped() {
        for (data, _) in places() {
            assert_eq!(way(Powers::Simple, &data, &Run::Normal, SHIPPED), None);
        }
    }
}
