//! What the test build's own lists hold for a picture, all made up, in one language.

use serde::Deserialize;

/// The kinds of a place for a backup, as the test build reads them (`apps/keyxtend/src/posed/made.rs`).
const PLACES: [&str; 2] = ["stick", "folder"];

/// `[made.*.*]`: copies, saved entries and places for a backup.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Lists {
    /// The copies, the pinned ones first, then the newest; an empty one is the made-up picture.
    pub copies: Vec<String>,
    /// How many of the first ones are pinned.
    pub pinned: usize,
    /// The logins, each with its name, its user and its password.
    pub logins: Vec<[String; 3]>,
    /// The people, each with their entry's name and an address.
    pub people: Vec<[String; 2]>,
    /// The places for a backup, each with its kind and its name.
    pub places: Vec<[String; 2]>,
}

impl Lists {
    /// Refuses a list that the test build would not read.
    pub fn check(&self) -> Result<(), String> {
        if self.pinned > self.copies.len() {
            return Err("more copies are pinned than there are".into());
        }
        let mut kinds = self.places.iter().map(|[kind, _]| kind);
        kinds
            .find(|kind| !PLACES.contains(&kind.as_str()))
            .map_or(Ok(()), |kind| Err(format!("no place is a {kind:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lists_that_the_test_build_reads_pass() {
        let place = |kind: &str| Lists {
            places: vec![[kind.into(), "Papers".into()]],
            ..Lists::default()
        };
        assert_eq!(place("folder").check(), Ok(()));
        assert!(place("cloud").check().is_err());
        let pinned = Lists {
            pinned: 1,
            ..Lists::default()
        };
        assert!(pinned.check().is_err());
    }
}
