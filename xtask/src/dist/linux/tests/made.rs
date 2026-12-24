//! The files the throwaway PC downloads: a small stage packed as the real one is, and the script made for it.

use super::*;
use crate::dist::tree::Commit;

/// The script for a small stage packed in `dir`, with the mouse rule's file at `rule`.
pub(super) fn script(dir: &Path, rule: &str) -> String {
    let stage = dir.join("stage");
    let real = |file: &str| match file {
        // A program that waits, so a test can see what becomes of a running copy.
        "bin/keyxtend" => std::fs::read("/usr/bin/sleep").unwrap(),
        _ if file.ends_with(".desktop") => {
            let name = file.rsplit('/').next().unwrap();
            std::fs::read(root().join("packaging/linux").join(name)).unwrap()
        }
        _ => vec![0; 1500],
    };
    for file in STAGED {
        let path = stage.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, real(file)).unwrap();
    }
    let files: Vec<PathBuf> = STAGED.iter().map(PathBuf::from).collect();
    let served = dir.join("served");
    std::fs::write(served.join("k.deb"), "the package").unwrap();
    // Far ahead, as for a PC whose clock is behind.
    let commit = Commit {
        time: 4_000_000_000,
        date: "2096-10-02".into(),
        hash: "07d5".into(),
    };
    let made = with(|p| {
        let kept = script::text(p, None).unwrap().replace(RULE, rule);
        let items = folder::items(p, &stage, &files, kept).unwrap();
        folder::pack(&items, p, &served.join("k.tar.xz"), &commit).unwrap();
        let file = |name: &str| Brought::read(&served.join(name), 64).unwrap();
        script::text(p, Some(&[file("k.deb"), file("k.tar.xz")])).unwrap()
    });
    made.replace(RULE, rule)
}

/// The mouse rule's real place, which no test may touch.
const RULE: &str = "/etc/udev/rules.d/70-keyxtend-input.rules";
