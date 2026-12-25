//! Tests of the commit's time and, on Linux, of the laid-out tree.

use super::*;

#[test]
fn the_commit_tells_its_time_and_its_day() {
    let want = Commit {
        time: 1_798_000_000,
        date: "2026-12-22".into(),
        hash: "07d5".into(),
    };
    assert_eq!(Commit::read("1798000000 2026-12-22 07d5\n"), Some(want));
    for bad in [
        "",
        "1798000000 2026-12-22",
        "x 2026-12-22 07d5",
        "1798000000 22-12-2026 07d5",
        "1 2026-12-2x 07d5",
        "1 2026-12-22 HEAD",
    ] {
        assert_eq!(Commit::read(bad), None, "{bad:?}");
    }
}

#[test]
fn this_projects_commit_reads() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let commit = commit(root).unwrap();
    assert!(commit.time > 1_700_000_000);
    assert_eq!(commit.hash.len(), 40);
}

#[test]
fn a_failed_step_says_the_programs_own_words() {
    let failed = run(git::git_command(None).arg("no-such-step")).unwrap_err();
    assert!(failed.to_string().contains("no-such-step"), "{failed}");
}

/// One thing of each kind; the staged file lies in `dir`.
#[cfg(unix)]
fn one_of_each(dir: &Path) -> Vec<Item> {
    let from = dir.join("program");
    std::fs::write(&from, "x").unwrap();
    let file = |runs: bool| What::File {
        from: from.clone(),
        runs,
    };
    let items = [
        ("opt/k/run", file(true)),
        ("opt/k/lib", file(false)),
        ("usr/share/note", What::Text("note".into())),
        ("usr/bin/run", What::Link("/opt/k/run".into())),
        ("DEBIAN/postinst", What::Script("#!/bin/sh\n".into())),
    ];
    items
        .map(|(at, what)| Item {
            at: at.into(),
            what,
        })
        .into()
}

#[cfg(unix)]
#[test]
fn the_tree_holds_each_item_with_its_rights_and_goes_at_the_end() {
    use std::os::unix::fs::PermissionsExt;
    let dir = crate::test_support::TempDir::new("dist-tree");
    let tree = Tree::of(one_of_each(dir.path()).iter()).unwrap();
    let mode = |rel: &str| {
        let meta = std::fs::metadata(tree.at(rel)).unwrap();
        meta.permissions().mode() & 0o7777
    };
    for (rel, want) in [
        ("opt", RUNS),
        ("opt/k", RUNS),
        ("opt/k/run", RUNS),
        ("opt/k/lib", PLAIN),
        ("usr/share/note", PLAIN),
        ("DEBIAN/postinst", RUNS),
    ] {
        assert_eq!(mode(rel), want, "{rel}");
    }
    let link = std::fs::read_link(tree.at("usr/bin/run")).unwrap();
    assert_eq!(link, Path::new("/opt/k/run"));
    let path = tree.path().to_path_buf();
    drop(tree);
    assert!(!path.exists());
}
