//! What a kept picture was taken by, as one number: cut anew it gets its marks from the rehearsal, so all that says where
//! things lie must still be as it was then.

use crate::shots::compose::Played;
use crate::shots::shown;
use crate::shots::table::{Moment, Scene, Step, Until};

/// The start and the factor of the 64-bit FNV-1a hash, by its authors.
const START: u64 = 0xcbf2_9ce4_8422_2325;
const FACTOR: u64 = 0x0100_0000_01b3;

/// The hash of `text`: the same in every build, which the standard library's does not promise.
fn hash(text: &str) -> u64 {
    let next = |all: u64, byte| (all ^ u64::from(byte)).wrapping_mul(FACTOR);
    text.bytes().fold(START, next)
}

/// The stamp of `scene` as `played` at `moment`: its steps, its desk, where the app's windows stand and the measured views
/// that its steps wait for. How the book cuts and marks its pictures is not in it.
pub fn stamp(played: &Played, scene: &Scene, moment: &Moment) -> String {
    let own = Scene {
        shot: Vec::new(),
        still: Vec::new(),
        ..scene.clone()
    };
    let views = scene.steps.iter().filter_map(|step| match step {
        Step::Until(Until::View(name)) => Some(shown::every(name, played.reads.lang)),
        _ => None,
    });
    let views: Vec<_> = views.collect();
    let desk = played.desks.first().map(|(_, desk)| desk);
    let all = format!("{own:?} {moment:?} {:?} {desk:?} {views:?}", played.stands);
    format!("{:016x}", hash(&all))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shots::table::tests::shipped;

    #[test]
    fn the_hash_is_the_one_its_authors_give() {
        assert_eq!(hash(""), START);
        assert_eq!(hash("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(hash("foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn each_view_that_a_scene_waits_for_is_measured_in_every_look_and_language() {
        let table = shipped();
        let steps = table.scene.iter().flat_map(|s| &s.steps);
        let names = steps.filter_map(|step| match step {
            Step::Until(Until::View(name)) => Some(name),
            _ => None,
        });
        for name in names {
            for lang in &table.lang {
                assert!(!shown::every(name, &lang.name).is_empty(), "{name}");
            }
        }
    }
}
