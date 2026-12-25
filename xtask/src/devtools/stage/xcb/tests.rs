//! X11's helper libraries: the table's rules, their places in the stage, and the hash each file must have.

use super::*;
use crate::test_support::TempDir;

/// The SHA-256 of `abc`.
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

/// A table with two libraries whose files hold `abc`.
fn xcb() -> Xcb {
    let libs = ["libxcb-a.so.0", "libxcb-b.so.1"];
    Xcb {
        from: "/usr/lib/x".into(),
        libs: libs.map(|l| (l.into(), ABC.into())).into(),
    }
}

/// The error the table gives after `change`.
fn invalid(change: impl FnOnce(&mut Xcb)) -> Option<ConfigError> {
    let mut table = xcb();
    change(&mut table);
    table.validate(Format::Elf).err()
}

#[test]
fn the_table_names_a_folder_and_each_library_with_its_hash() {
    assert_eq!(invalid(|_| ()), None);
    let whole = Some(ConfigError::Lacks("xcb", "a whole path"));
    assert_eq!(invalid(|x| x.from = "usr/lib".into()), whole);
    assert_eq!(invalid(|x| x.from = "/usr/../lib".into()), whole);
    let empty = Some(ConfigError::EmptyList("xcb"));
    assert_eq!(invalid(|x| x.libs.clear()), empty);
    let add = |name: &str, hash: &str| {
        let (name, hash) = (name.to_owned(), hash.to_owned());
        invalid(move |x| drop(x.libs.insert(name, hash)))
    };
    assert_eq!(add("../l.so.0", ABC), Some(ConfigError::NotPlain("xcb")));
    let not_lib = Some(ConfigError::NotType("xcb", "so"));
    assert_eq!(add("libxcb.dll", ABC), not_lib);
    let hash = Some(ConfigError::Lacks("xcb", "a SHA-256 for each library"));
    for bad in ["", "abc", &ABC.to_uppercase(), &ABC.replace('b', "g")] {
        assert_eq!(add("libxcb-c.so.0", bad), hash, "{bad}");
    }
}

#[test]
fn a_library_that_is_not_the_reviewed_file_is_refused() {
    let (dir, table) = (TempDir::new("xcb"), xcb());
    let lib = Path::new("lib");
    let files = table.plan(Path::new(&table.from), lib);
    assert_eq!(files[0].from, Path::new("/usr/lib/x").join("libxcb-a.so.0"));
    std::fs::create_dir(dir.path().join(lib)).unwrap();
    for file in &files {
        assert!(table.holds(&file.to, lib) && !table.holds(&file.to, Path::new("bin")));
        std::fs::write(dir.path().join(&file.to), "abc").unwrap();
    }
    assert_eq!(table.check(dir.path(), lib), Ok(()));
    let changed = &files[1].to;
    std::fs::write(dir.path().join(changed), "abd").unwrap();
    let refused = StageError::NotReviewed {
        by: paths::text(changed),
        got: sha256(b"abd"),
    };
    assert!(refused.to_string().contains("THIRD_PARTY.md"), "{refused}");
    assert_eq!(table.check(dir.path(), lib), Err(refused.into()));
    std::fs::remove_file(dir.path().join(changed)).unwrap();
    assert!(matches!(
        table.check(dir.path(), lib),
        Err(DevError::Io(why)) if why.contains("libxcb-b.so.1")
    ));
}
