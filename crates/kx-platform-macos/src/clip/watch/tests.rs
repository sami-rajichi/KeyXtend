//! The watch, the reads and the writer on a pasteboard of each test's own, so the Mac's clipboard is never touched.

use super::super::MacClipboardWriter;
use super::*;
use kx_module_api::ports::{ClipPart, ClipboardWriter};
use kx_test_support::tempdir::TempDir;
use objc2::rc::Retained;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::NSString;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::mpsc;

const WAIT: ClipWait = ClipWait {
    open_ms: 1000,
    poll_ms: 5,
};
const CFG: ClipConfig = ClipConfig {
    max_bytes: 1 << 16,
    wait: WAIT,
};
/// The longest a test waits for a note.
const SOON: Duration = Duration::from_secs(5);

/// A test's own pasteboard, its watch and its notes.
struct Rig {
    board: MacClipboard,
    write: MacClipboardWriter,
    notes: mpsc::Receiver<ClipNote>,
    _run: Box<dyn ClipRun>,
    name: String,
}

impl Rig {
    fn new(name: &str) -> Self {
        let name = format!("app.keyxtend.test.{name}.{}", std::process::id());
        let board = MacClipboard(Place::named(&name));
        let write = MacClipboardWriter(Place::named(&name));
        let (tell, notes) = mpsc::channel();
        let hear = move |note| tell.send(note).unwrap_or_default();
        let run = board.watch(CFG, Box::new(hear)).unwrap();
        Self {
            board,
            write,
            notes,
            _run: run,
            name,
        }
    }

    /// The next note.
    fn note(&self) -> ClipNote {
        self.notes.recv_timeout(SOON).expect("a note")
    }

    /// Another app's copy: each type with its text, all in one item.
    fn copy(&self, types: &[(&str, &str)]) {
        let _held = Board::open(&self.board.0, WAIT).unwrap();
        let board = self.other();
        board.clearContents();
        for (name, text) in types {
            assert!(board.setString_forType(&NSString::from_str(text), &NSString::from_str(name)));
        }
    }

    /// The pasteboard as another app has it.
    fn other(&self) -> Retained<NSPasteboard> {
        NSPasteboard::pasteboardWithName(&NSString::from_str(&self.name))
    }

    fn read(&self) -> Result<Option<String>, ClipError> {
        let read = self.board.text(WAIT, 100)?;
        Ok(read.map(|s| s.expose().to_string()))
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _held = Board::open(&self.board.0, WAIT);
        self.other().clearContents();
    }
}

fn text(text: &str) -> ClipPart {
    ClipPart::Text(Redacted::new(text.to_owned()))
}

/// The parts of a copy told.
fn parts(note: ClipNote) -> Vec<ClipPart> {
    match note {
        ClipNote::Copied { parts, .. } => parts,
        other => panic!("not a copy: {other:?}"),
    }
}

#[test]
fn another_app_s_copy_is_told_with_its_text_and_html() {
    let rig = Rig::new("copy");
    rig.copy(&[
        ("public.utf8-plain-text", "مرحبا été"),
        ("public.html", "<b>a</b>"),
    ]);
    let html = ClipPart::Html(Redacted::new(b"<b>a</b>".to_vec()));
    assert_eq!(parts(rig.note()), [html, text("مرحبا été")]);
    assert_eq!(rig.read().unwrap().as_deref(), Some("مرحبا été"));
}

#[test]
fn a_password_manager_s_copy_is_told_as_marked_and_lends_no_text() {
    let rig = Rig::new("marked");
    rig.copy(&[
        ("public.utf8-plain-text", "a"),
        ("org.nspasteboard.ConcealedType", ""),
    ]);
    assert!(matches!(rig.note(), ClipNote::Marked { .. }));
    let lent = rig.board.unmarked_text(WAIT, 100).unwrap_err();
    assert_eq!(lent, ClipError::Marked);
}

#[test]
fn our_hidden_write_is_ours_and_a_kept_one_is_told_as_any_copy() {
    let rig = Rig::new("ours");
    rig.write.write(&[text("a")], WAIT).unwrap();
    assert_eq!(rig.note(), ClipNote::Ours);
    assert!(rig.board.unmarked_text(WAIT, 100).unwrap().is_some());
    rig.write.write_lent(&[text("b")], WAIT).unwrap();
    assert_eq!(rig.note(), ClipNote::Ours);
    let lent = rig.board.unmarked_text(WAIT, 100).unwrap_err();
    assert_eq!(lent, ClipError::Marked, "a lent text is never lent again");
    rig.write.write_kept(&[text("c")], WAIT).unwrap();
    assert_eq!(parts(rig.note()), [text("c")]);
}

/// A file's device and number, which every path to it shares, however macOS spells the path.
fn file_id(path: &Path) -> (u64, u64) {
    let meta = std::fs::metadata(path).unwrap();
    (meta.dev(), meta.ino())
}

#[test]
fn files_written_come_back_as_the_same_files_in_order() {
    let rig = Rig::new("files");
    let dir = TempDir::new("clip-files").unwrap();
    let files = ["a b.txt", "été.txt"].map(|n| dir.path().join(n));
    for f in &files {
        std::fs::write(f, "x").unwrap();
    }
    let part = ClipPart::Files(Redacted::new(files.to_vec()));
    rig.write
        .write_kept(std::slice::from_ref(&part), WAIT)
        .unwrap();
    let back = parts(rig.note());
    let [ClipPart::Files(got)] = back.as_slice() else {
        panic!("one list of files");
    };
    let ids = |paths: &[PathBuf]| paths.iter().map(|p| file_id(p)).collect::<Vec<_>>();
    let (got, want) = (ids(got.expose()), ids(&files));
    let sorted = |mut v: Vec<(u64, u64)>| {
        v.sort_unstable();
        v
    };
    assert_eq!(sorted(got.clone()), sorted(want.clone()), "the same files");
    assert_eq!(got, want, "in the order written");
    let facts = rig.board.files(&Redacted::new(files.to_vec()));
    assert_eq!(facts.len(), files.len());
}

#[test]
fn an_empty_clipboard_is_a_clear_and_a_copy_past_the_cap_is_too_big() {
    let rig = Rig::new("clear");
    rig.copy(&[("public.utf8-plain-text", &"a".repeat(1 << 17))]);
    assert!(matches!(rig.note(), ClipNote::TooBig { bytes, .. } if bytes == 1 << 17));
    assert_eq!(rig.read(), Err(ClipError::TooLong));
    rig.copy(&[]);
    assert!(matches!(rig.note(), ClipNote::Cleared { .. }));
    assert_eq!(rig.read(), Ok(None));
}

#[test]
fn a_write_of_nothing_is_ours_too_and_leaves_no_text() {
    let rig = Rig::new("nothing");
    rig.write.write(&[], WAIT).unwrap();
    assert_eq!(rig.note(), ClipNote::Ours);
    assert_eq!(rig.read(), Ok(None));
}
