use super::*;
use std::cell::RefCell;
use std::path::{MAIN_SEPARATOR_STR, PathBuf};

/// A path from the root down through `parts`, on every system.
fn rooted(parts: &[&str]) -> PathBuf {
    parts
        .iter()
        .fold(PathBuf::from(MAIN_SEPARATOR_STR), |p, part| p.join(part))
}

/// The folder these tests show, and the one above it.
fn models() -> PathBuf {
    rooted(&["data", "models"])
}

/// A recording disk: whether it is local, the parts that are not plain folders, and every call in order.
#[derive(Default)]
struct Fake {
    away: bool,
    odd: Vec<(PathBuf, Found)>,
    log: RefCell<Vec<String>>,
}

impl Fake {
    fn with(path: PathBuf, found: Found) -> Self {
        Self {
            odd: vec![(path, found)],
            ..Self::default()
        }
    }

    fn note(&self, call: &str, path: &Path) {
        let line = format!("{call} {}", path.display());
        self.log.borrow_mut().push(line);
    }

    fn at(&self, path: &Path) -> Found {
        let odd = self.odd.iter().find(|(p, _)| p == path);
        odd.map_or(Found::Folder, |(_, f)| *f)
    }

    fn last(&self) -> Option<String> {
        self.log.borrow().last().cloned()
    }
}

impl Disk for Fake {
    type Hold = PathBuf;

    fn local(&self, folder: &Path) -> bool {
        self.note("local", folder);
        !self.away
    }

    fn found(&self, path: &Path) -> Found {
        self.note("found", path);
        self.at(path)
    }

    fn hold(&self, folder: &Path) -> Result<PathBuf, Found> {
        self.note("hold", folder);
        match self.at(folder) {
            Found::Folder => Ok(folder.to_owned()),
            odd => Err(odd),
        }
    }
}

#[test]
fn a_plain_folder_is_held_after_its_disk_and_each_folder_from_the_root_down() {
    let fake = Fake::default();
    assert_eq!(hold_plain(&fake, &models()), Ok(models()));
    let want = [
        format!("local {}", models().display()),
        format!("found {}", rooted(&[]).display()),
        format!("found {}", rooted(&["data"]).display()),
        format!("hold {}", models().display()),
    ];
    assert_eq!(*fake.log.borrow(), want);
}

#[test]
fn a_folder_off_a_fixed_local_disk_is_a_bad_path_and_nothing_on_it_is_read() {
    let fake = Fake {
        away: true,
        ..Fake::default()
    };
    assert_eq!(hold_plain(&fake, &models()), Err(FolderError::BadPath));
    assert_eq!(fake.log.borrow().len(), 1);
}

#[test]
fn a_link_or_nothing_above_the_folder_stops_before_it_is_held() {
    for (odd, error) in [
        (Found::Linked, FolderError::Linked),
        (Found::Other, FolderError::Missing),
    ] {
        let fake = Fake::with(rooted(&["data"]), odd);
        assert_eq!(hold_plain(&fake, &models()), Err(error));
        let above = format!("found {}", rooted(&["data"]).display());
        assert_eq!(fake.last(), Some(above));
    }
}

#[test]
fn the_folder_itself_as_a_link_nothing_or_on_another_disk_is_refused_at_its_hold() {
    for (odd, error) in [
        (Found::Linked, FolderError::Linked),
        (Found::Other, FolderError::Missing),
        (Found::Away, FolderError::BadPath),
    ] {
        let fake = Fake::with(models(), odd);
        assert_eq!(hold_plain(&fake, &models()), Err(error));
        assert_eq!(fake.last(), Some(format!("hold {}", models().display())));
    }
}
