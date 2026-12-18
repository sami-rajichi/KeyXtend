//! The clipboard on a live X server: our writes come back as the port says, and a pretend app's copies are read, named
//! or left alone.

use super::rig::{App, Display};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    AppRef, ClipConfig, ClipError, ClipNote, ClipPart, ClipRun, ClipWait, Clipboard,
    ClipboardWriter, ImageCodec,
};
use kx_platform_linux::Server;
use kx_platform_linux::clip::{LinuxClipboard, LinuxClipboardWriter};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

/// How long a note may take, past an app's whole answering time.
const DEADLINE: Duration = Duration::from_secs(10);
const WAIT: ClipWait = ClipWait {
    open_ms: 100,
    poll_ms: 10,
};
const CAP: u64 = 8 << 20;
/// A text past one transfer's piece, so it goes in pieces.
const LARGE: usize = 3 << 20;
const CHARS: usize = 4 << 20;
/// How often two copies are made to cross.
const ROUNDS: usize = 200;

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

/// A watch on this display that keeps `max_bytes` at most.
fn watch(server: Server, max_bytes: u64) -> Heard {
    let (tell, heard) = mpsc::channel();
    let cfg = ClipConfig {
        max_bytes,
        wait: WAIT,
    };
    let tell = Box::new(move |note| drop(tell.send(note)));
    Heard(heard, LinuxClipboard::new(server).watch(cfg, tell).unwrap())
}

fn text(text: &str) -> ClipPart {
    ClipPart::Text(Redacted::new(text.to_owned()))
}

/// The clipboard's text, read as a take does.
fn read(max: usize) -> Result<Option<String>, ClipError> {
    let got = LinuxClipboard::new(Server::X11).text(WAIT, max)?;
    Ok(got.map(|t| t.expose().to_string()))
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_hidden_write_is_told_as_ours_and_still_pastes() {
    let (_d, _turn) = Display::open();
    let heard = watch(Server::X11, CAP);
    let writer = LinuxClipboardWriter::default();
    writer.write(&[text("Été مرحبا")], WAIT).unwrap();
    assert_eq!(heard.next(), ClipNote::Ours);
    assert_eq!(read(CHARS), Ok(Some("Été مرحبا".to_owned())));
    assert!(
        LinuxClipboard::new(Server::X11)
            .unmarked_text(WAIT, CHARS)
            .unwrap()
            .is_some()
    );
    writer.write_lent(&[text("lent")], WAIT).unwrap();
    assert_eq!(heard.next(), ClipNote::Ours);
    let private = LinuxClipboard::new(Server::X11).unmarked_text(WAIT, CHARS);
    assert_eq!(private.err(), Some(ClipError::Marked));
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_kept_write_comes_back_whole_in_every_kind_and_size() {
    let (_d, _turn) = Display::open();
    let heard = watch(Server::X11, CAP);
    let writer = LinuxClipboardWriter::default();
    let html = ClipPart::Html(Redacted::new(b"<b>a</b>".to_vec()));
    let rich = [html, text("a")];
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
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_text_or_a_copy_past_its_cap_is_refused() {
    let (_d, _turn) = Display::open();
    let heard = watch(Server::X11, 4);
    let writer = LinuxClipboardWriter::default();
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
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn another_app_s_copy_is_read_with_its_program_s_name_and_ends_ours() {
    let (_d, _turn) = Display::open();
    let heard = watch(Server::X11, CAP);
    let writer = LinuxClipboardWriter::default();
    writer.write(&[text("ours")], WAIT).unwrap();
    assert_eq!(heard.next(), ClipNote::Ours);
    let app = App::copies(&[("UTF8_STRING", b"theirs"), ("STRING", b"theirs")]);
    let name = std::env::current_exe().unwrap();
    let name = name.file_name().unwrap().to_string_lossy().into_owned();
    let app_ref = Some(AppRef {
        id: name.to_lowercase(),
        name,
    });
    let parts = vec![text("theirs")];
    assert_eq!(
        heard.next(),
        ClipNote::Copied {
            parts,
            app: app_ref
        }
    );
    assert_eq!(read(CHARS), Ok(Some("theirs".to_owned())));
    drop(app);
    assert_eq!(heard.next(), ClipNote::Cleared { app: None });
    assert_eq!(read(CHARS), Ok(None));
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_copy_the_desktop_keeps_on_after_its_app_closed_is_told_once() {
    let (_d, _turn) = Display::open();
    let heard = watch(Server::X11, CAP);
    let app = App::copies(&[("text/html", b"<b>a</b>"), ("UTF8_STRING", b"a")]);
    assert_eq!(heard.parts().len(), 2);
    drop(app);
    assert_eq!(heard.next(), ClipNote::Cleared { app: None });
    let kept = App::copies(&[("UTF8_STRING", b"a")]);
    kept.was_read();
    let _next = App::copies(&[("UTF8_STRING", b"b")]);
    assert_eq!(heard.parts(), [text("b")], "the kept one told nothing");
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_password_manager_s_copy_is_left_alone() {
    let (_d, _turn) = Display::open();
    // On Wayland the owner is the compositor, so no app is named.
    let heard = watch(Server::Wayland, CAP);
    let hint = "x-kde-passwordManagerHint";
    let _secret = App::copies(&[("UTF8_STRING", b"a"), (hint, b"secret")]);
    assert_eq!(heard.next(), ClipNote::Marked { app: None });
    let private = LinuxClipboard::new(Server::Wayland).unmarked_text(WAIT, CHARS);
    assert_eq!(private.err(), Some(ClipError::Marked));
    let _plain = App::copies(&[("UTF8_STRING", b"b"), (hint, b"public")]);
    assert_eq!(heard.parts(), [text("b")]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn an_app_that_never_answers_is_told_as_busy_and_the_watch_goes_on() {
    let (_d, _turn) = Display::open();
    let heard = watch(Server::X11, CAP);
    let _silent = App::silent();
    assert_eq!(heard.next(), ClipNote::Busy);
    let _next = App::copies(&[("UTF8_STRING", b"after")]);
    assert_eq!(heard.parts(), [text("after")]);
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_copy_that_brings_no_byte_counts_as_an_empty_clipboard() {
    let (_d, _turn) = Display::open();
    let clip = LinuxClipboard::new(Server::Wayland);
    let no: &[u8] = b"";
    // As GNOME keeps on for an app that closed before it gave its text.
    let kept = [("UTF8_STRING", no), ("TIMESTAMP", b"1234")];
    let app = App::copies(&kept);
    assert!(clip.empty());
    drop(app);
    let _drawing = App::copies(&[("UTF8_STRING", no), ("application/x-drawing", b"lines")]);
    assert!(!clip.empty(), "what we cannot name may be there");
    let _silent = App::silent();
    assert!(!clip.empty(), "an app that never answers");
}

#[test]
#[ignore = "needs an X server: run under xvfb-run -a with --ignored"]
fn a_copy_of_ours_that_crosses_another_apps_is_never_empty() {
    let (_d, _turn) = Display::open();
    let writer = LinuxClipboardWriter::default();
    writer.write(&[text("first")], WAIT).unwrap();
    // Many rounds, each with another moment between the two, as they cross only now and then.
    for round in 0..ROUNDS {
        let other = thread::spawn(|| App::copies(&[("UTF8_STRING", b"theirs")]));
        let mut ours = Ok(());
        while ours.is_ok() && !other.is_finished() {
            ours = writer.write(&[text("ours")], WAIT);
        }
        let _other = other.join().unwrap();
        let got = read(CHARS).unwrap();
        assert!(
            matches!(got.as_deref(), Some("ours" | "theirs")),
            "round {round}"
        );
    }
}
