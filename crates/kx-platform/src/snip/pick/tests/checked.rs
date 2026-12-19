//! The checks every system's dialogs share, over a stand-in that answers one path: no system's answer is trusted.

use super::*;

/// Dialogs whose user always chose this path, or cancelled.
struct Chose(Option<PathBuf>);

impl Dialogs for Chose {
    fn show(&self, _: PickAsk<'static>, _: &PickLimits) -> Result<Option<PathBuf>, AskError> {
        Ok(self.0.clone())
    }
}

/// The dialogs port over `chose`, with the fake Snips folder.
fn port(chose: Option<&str>) -> CheckedFileAsk<Chose> {
    let folder = asker(&Script::default()).folder;
    CheckedFileAsk::over(Chose(chose.map(native_path)), folder)
}

#[test]
fn a_whole_path_of_the_asked_kind_is_taken_and_a_cancel_is_none() {
    let saved = port(Some(CHOSEN)).save(&proposed(), &limits()).unwrap();
    let want = SnipFile::new(native_path(CHOSEN), FileKind::Png).unwrap();
    assert_eq!(saved.expect("a file chosen").file(), &want);
    let none = port(None).save(&proposed(), &limits()).unwrap();
    assert!(none.is_none());
}

#[test]
fn an_odd_path_and_one_in_the_unsaved_part_are_refused() {
    let inside = format!("{SNIPS}/{UNSAVED_DIR}/a.png");
    let odd = ["C:/Users/someone/a.mp4", "a.png", inside.as_str()];
    for path in odd {
        let got = port(Some(path)).save(&proposed(), &limits());
        assert_eq!(got.err(), Some(AskError::BadPath), "{path}");
    }
    let at = FolderPath::new(native_path(PICTURES)).unwrap();
    let got = port(Some("Pictures")).folder(&at, &limits());
    assert_eq!(got.err(), Some(AskError::BadPath));
}
