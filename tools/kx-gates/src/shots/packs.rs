//! The free word collections that the test build offers its words from: they lie beside its program, and without them no
//! word shows, so a run that would wait for words is refused before anything opens.

use std::path::Path;

use kx_module_api::ports::{PACK_DIR, pack_file};

use super::plan::Plan;

/// Refuses `plan` when a scene of it wants words and the test build `program` has none in one of its languages.
pub fn there(program: &Path, plan: &Plan) -> Result<(), String> {
    if plan.jobs.iter().all(|j| j.scene.pose.before.is_none()) {
        return Ok(());
    }
    let dir = program.with_file_name(PACK_DIR);
    let has = |iso: &str| pack_file(iso).is_some_and(|file| dir.join(file).is_file());
    let without = plan.langs.iter().find(|l| !has(&l.name));
    without.map_or(Ok(()), |l| {
        Err(format!(
            "the test build has no words for {}, so nothing was taken: copy the product's word packs to {}",
            l.name,
            dir.display()
        ))
    })
}

#[cfg(test)]
mod tests {
    use kx_test_support::tempdir::TempDir;

    use super::*;
    use crate::shots::ask::Ask;
    use crate::shots::plan::Pace;
    use crate::shots::table::tests::shipped;

    #[test]
    fn a_run_that_waits_for_words_needs_the_packs_of_its_languages_beside_the_test_build() {
        let (table, dir) = (shipped(), TempDir::new("shots-packs").expect("a folder"));
        let program = dir.path().join("test.exe");
        let there = |only: &str, langs: &[&str]| {
            let ask = Ask {
                only: vec![only.into()],
                langs: langs.iter().map(ToString::to_string).collect(),
                ..Ask::default()
            };
            let pace = Pace {
                go: 1,
                click: 1,
                hold: 1,
            };
            let plan = Plan::new(&table, &ask, pace).expect("a plan");
            super::there(&program, &plan)
        };
        assert_eq!(there("mouse-ring", &[]), Ok(()), "it waits for no word");
        let why = there("words-row-finish", &[]).expect_err("no packs");
        assert!(why.contains("en") && why.contains(PACK_DIR), "{why}");
        let words = dir.path().join(PACK_DIR);
        std::fs::create_dir(&words).expect("a folder");
        std::fs::write(words.join("en.kxw"), "").expect("a file");
        assert_eq!(there("words-row-finish", &["en"]), Ok(()));
        let why = there("words-row-finish", &[]).expect_err("one is missing");
        assert!(why.contains("fr"), "{why}");
    }
}
