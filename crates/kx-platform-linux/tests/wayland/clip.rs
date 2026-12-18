//! Our writes come back as the port says, and a Wayland app reads our copy and is heard copying.

use kx_module_api::Redacted;
use kx_module_api::ports::{
    ClipConfig, ClipError, ClipNote, ClipPart, ClipRun, ClipWait, Clipboard, ClipboardWriter,
    ImageCodec,
};
use kx_platform_linux::clip::{WaylandClipboard, WaylandClipboardWriter, offered};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// How long a note may take, past an app's whole answering time.
const DEADLINE: Duration = Duration::from_secs(10);
const WAIT: ClipWait = ClipWait {
    open_ms: 100,
    poll_ms: 10,
};
const CAP: u64 = 8 << 20;
/// A text past a pipe's room and one piece, so it goes in pieces.
const LARGE: usize = 3 << 20;
const CHARS: usize = 4 << 20;
/// The variable naming the GTK helper that copies and pastes as a Wayland app.
const APP: &str = "KX_WL_APP";

/// A watch and the notes it tells.
struct Heard(
    Receiver<ClipNote>,
    #[expect(dead_code, reason = "dropping it ends the watch")] Box<dyn ClipRun>,
);

impl Heard {
    fn next(&self) -> ClipNote {
        self.0.recv_timeout(DEADLINE).expect("a note")
    }

    /// The parts of the next copy.
    fn parts(&self) -> Vec<ClipPart> {
        match self.next() {
            ClipNote::Copied { parts, .. } => parts,
            note => panic!("not a copy: {note:?}"),
        }
    }
}

/// A watch that keeps `max_bytes` at most, in a session that offers data control.
fn watch(max_bytes: u64) -> Heard {
    assert!(
        offered(),
        "run in a Wayland session whose compositor offers data control"
    );
    let (tell, heard) = mpsc::channel();
    let cfg = ClipConfig {
        max_bytes,
        wait: WAIT,
    };
    let tell = Box::new(move |note| drop(tell.send(note)));
    Heard(heard, WaylandClipboard.watch(cfg, tell).unwrap())
}

fn text(text: &str) -> ClipPart {
    ClipPart::Text(Redacted::new(text.to_owned()))
}

/// The clipboard's text, read as a take does.
fn read(max: usize) -> Result<Option<String>, ClipError> {
    let got = WaylandClipboard.text(WAIT, max)?;
    Ok(got.map(|t| t.expose().to_string()))
}

/// What the GTK helper prints when run with `args`, as a Wayland app.
fn app(args: &[&str]) -> String {
    let helper = std::env::var(APP).expect("KX_WL_APP names the GTK helper");
    let mut run = Command::new("python3");
    run.arg(helper).args(args).env("GDK_BACKEND", "wayland");
    let out = run.stderr(Stdio::null()).output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
#[ignore = "needs a Wayland session with data control, such as KDE's"]
fn a_hidden_write_is_told_as_ours_and_still_pastes() {
    let heard = watch(CAP);
    let writer = WaylandClipboardWriter::default();
    writer.write(&[text("Été مرحبا")], WAIT).unwrap();
    assert_eq!(heard.next(), ClipNote::Ours);
    assert_eq!(read(CHARS), Ok(Some("Été مرحبا".to_owned())));
    assert!(
        WaylandClipboard
            .unmarked_text(WAIT, CHARS)
            .unwrap()
            .is_some()
    );
    writer.write_lent(&[text("lent")], WAIT).unwrap();
    assert_eq!(heard.next(), ClipNote::Ours);
    let private = WaylandClipboard.unmarked_text(WAIT, CHARS);
    assert_eq!(private.err(), Some(ClipError::Marked));
}

#[test]
#[ignore = "needs a Wayland session with data control, such as KDE's"]
fn a_kept_write_comes_back_whole_in_every_kind_and_size() {
    let heard = watch(CAP);
    let writer = WaylandClipboardWriter::default();
    let rich = [
        ClipPart::Html(Redacted::new(b"<b>a</b>".to_vec())),
        text("a"),
    ];
    writer.write_kept(&rich, WAIT).unwrap();
    assert_eq!(heard.parts(), rich);
    let files = [ClipPart::Files(Redacted::new(vec![PathBuf::from(
        "/home/alex/a b",
    )]))];
    writer.write_kept(&files, WAIT).unwrap();
    assert_eq!(heard.parts(), files);
    let large = [text(&"é".repeat(LARGE / 2))];
    writer.write_kept(&large, WAIT).unwrap();
    assert!(heard.parts() == large, "a large text in pieces");
    let bytes = Redacted::new(vec![7; LARGE]);
    let picture = [ClipPart::Image {
        codec: ImageCodec::Png,
        bytes,
    }];
    writer.write_kept(&picture, WAIT).unwrap();
    assert!(heard.parts() == picture, "a large picture in pieces");
}

#[test]
#[ignore = "needs a Wayland session with data control, such as KDE's"]
fn a_text_or_a_copy_past_its_cap_is_refused() {
    let heard = watch(4);
    let writer = WaylandClipboardWriter::default();
    writer.write_kept(&[text("12345")], WAIT).unwrap();
    assert!(matches!(heard.next(), ClipNote::TooBig { bytes: 5, .. }));
    assert_eq!(read(4), Err(ClipError::TooLong));
    assert_eq!(read(5), Ok(Some("12345".to_owned())));
    writer
        .write_kept(&[text(&"a".repeat(LARGE))], WAIT)
        .unwrap();
    assert_eq!(read(LARGE - 1), Err(ClipError::TooLong), "in pieces");
}

#[test]
#[ignore = "needs KDE's Wayland session and KX_WL_APP naming the GTK helper"]
fn a_wayland_app_pastes_our_copy_and_its_own_copy_is_heard() {
    let heard = watch(CAP);
    let writer = WaylandClipboardWriter::default();
    writer.write_kept(&[text("from KeyXtend")], WAIT).unwrap();
    assert_eq!(heard.parts(), [text("from KeyXtend")]);
    assert!(
        app(&["paste"]).contains("from KeyXtend"),
        "the app pasted ours"
    );
    assert!(app(&["copy", "from the app"]).contains("copied"));
    assert_eq!(heard.parts(), [text("from the app")]);
}
