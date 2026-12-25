//! Tests of the one command: what every system can prove of the script's text and of the folder, and, on Linux, the
//! script itself run in a throwaway home with the real tools and a made-up network.

use std::collections::BTreeSet;

use super::*;
use crate::dist::config::tests::shipped;
use crate::dist::deb::tests::{STAGED, root, stage_config};
use crate::dist::facts::tests::sample;
use crate::dist::tree::What;
use crate::test_support::TempDir;

#[cfg(target_os = "linux")]
mod asks;
#[cfg(target_os = "linux")]
mod broken;
#[cfg(target_os = "linux")]
mod care;
#[cfg(target_os = "linux")]
mod copy;
#[cfg(target_os = "linux")]
mod cut;
#[cfg(target_os = "linux")]
mod held;
#[cfg(target_os = "linux")]
mod line;
#[cfg(target_os = "linux")]
mod lost;
#[cfg(target_os = "linux")]
mod made;
#[cfg(target_os = "linux")]
mod pc;
#[cfg(target_os = "linux")]
mod removal;
#[cfg(target_os = "linux")]
mod steps;
#[cfg(target_os = "linux")]
mod stops;
#[cfg(target_os = "linux")]
mod system;
mod text;
#[cfg(target_os = "linux")]
mod turns;
#[cfg(target_os = "linux")]
mod ways;

/// Runs `job` with the parts of the shipped tables and the sample facts.
fn with<T>(job: impl FnOnce(&Parts) -> T) -> T {
    let (stage, config, facts) = (stage_config(), shipped(), sample());
    job(&Parts {
        root: &root(),
        stage: &stage,
        config: &config,
        facts: &facts,
    })
}

/// The two files a script brings, made in `dir`: `package` and `archive` by their bytes.
fn brought(dir: &Path, package: &[u8], archive: &[u8]) -> [Brought; 2] {
    [("k.deb", package), ("k.tar.xz", archive)].map(|(name, bytes)| {
        std::fs::write(dir.join(name), bytes).unwrap();
        Brought::read(&dir.join(name), 2048).unwrap()
    })
}

#[test]
fn the_folder_holds_the_stage_the_agreements_and_a_way_out() {
    let files: Vec<PathBuf> = STAGED.iter().map(PathBuf::from).collect();
    let made = with(|p| folder::items(p, Path::new("stage"), &files, "the script".into()));
    let items = made.unwrap();
    let at = |place: &str| &items.iter().find(|i| i.at == place).expect(place).what;
    for (place, want) in [
        ("keyxtend/bin/keyxtend", true),
        ("keyxtend/bin/keyxtend-worker", true),
        ("keyxtend/bin/libggml.so.1", false),
        ("keyxtend/share/applications/keyxtend.desktop", false),
    ] {
        assert!(
            matches!(at(place), What::File { runs, .. } if *runs == want),
            "{place}"
        );
    }
    let kept = What::Text("the script".into());
    assert_eq!(at("keyxtend/install.sh"), &kept);
    let agreement = at("keyxtend/bin/licenses/agreement-ar.txt");
    assert!(matches!(agreement, What::Text(text) if text.contains("KeyXtend")));
    let places: BTreeSet<&str> = items.iter().map(|i| i.at.as_str()).collect();
    assert_eq!(places.len(), STAGED.len() + 4);
    assert!(places.iter().all(|p| p.starts_with("keyxtend/")));
}

/// The app looks for the script beside its own folder under the name the website serves it by.
#[test]
fn the_kept_copy_has_the_scripts_own_name() {
    let kept = crate::dist::app::Own::read().unwrap().kept;
    assert_eq!(shipped().linux.install.file(), Path::new(&kept));
}
