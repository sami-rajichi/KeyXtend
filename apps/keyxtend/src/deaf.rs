//! The clipboard of the gate build that is filmed for the book: its watch hears nothing, so nothing that the person at
//! the PC copies meanwhile is read or kept, while the Clipboard key looks as it does for everyone.

use kx_module_api::ports::{
    ClipConfig, ClipError, ClipNote, ClipRun, ClipWait, Clipboard, FileFact,
};
use kx_module_api::{Redacted, Secret};
use std::path::PathBuf;
use std::sync::Arc;

/// What the log says once the clipboard history got this watch; the picture tool goes on only with it.
pub const LINE: &str = "the clipboard watch hears nothing: a gate build, never for daily use";

/// The system's clipboard with a watch that tells nothing; everything else is the system's own.
pub struct Deaf(pub Arc<dyn Clipboard>);

/// A watch that never tells anything.
struct Idle;

impl ClipRun for Idle {}

impl Clipboard for Deaf {
    fn watch(
        &self,
        _: ClipConfig,
        _: Box<dyn Fn(ClipNote) + Send>,
    ) -> Result<Box<dyn ClipRun>, ClipError> {
        tracing::warn!("{LINE}");
        Ok(Box::new(Idle))
    }

    fn files(&self, paths: &Redacted<Vec<PathBuf>>) -> Vec<FileFact> {
        self.0.files(paths)
    }

    fn text(&self, wait: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        self.0.text(wait, max_chars)
    }

    fn unmarked_text(&self, wait: ClipWait, max_chars: usize) -> Result<Option<Secret>, ClipError> {
        self.0.unmarked_text(wait, max_chars)
    }

    fn empty(&self) -> bool {
        self.0.empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kx_module_api::ports::ClipPart;
    use kx_platform_fake::FakeClipboard;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const WAIT: ClipWait = ClipWait {
        open_ms: 1,
        poll_ms: 1,
    };

    #[test]
    fn a_copy_made_meanwhile_never_reaches_the_app() {
        let real = FakeClipboard::new();
        let heard = Arc::new(AtomicUsize::new(0));
        let deaf = Deaf(Arc::new(real.clone()));
        let count = Arc::clone(&heard);
        let cfg = ClipConfig {
            max_bytes: 1,
            wait: WAIT,
        };
        let tell = Box::new(move |_| {
            count.fetch_add(1, Ordering::Relaxed);
        });
        let run = deaf.watch(cfg, tell).expect("a watch, so the key stays on");
        real.push(ClipNote::Copied {
            parts: vec![ClipPart::Text(Redacted::new("private".into()))],
            app: None,
        });
        assert_eq!((real.watches(), heard.load(Ordering::Relaxed)), (0, 0));
        drop(run);
    }

    #[test]
    fn what_the_app_reads_for_itself_is_the_systems_own() {
        let real = FakeClipboard::new();
        real.set_text(Some("mine"));
        real.set_empty(true);
        let deaf = Deaf(Arc::new(real.clone()));
        assert!(deaf.empty() && deaf.text(WAIT, 9).is_ok_and(|t| t.is_some()));
        assert!(deaf.unmarked_text(WAIT, 9).is_ok_and(|t| t.is_some()));
        let paths = Redacted::new(vec![PathBuf::from("none")]);
        assert_eq!(deaf.files(&paths), real.files(&paths));
    }
}
