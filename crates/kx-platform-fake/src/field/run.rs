//! The fake's live run: reads cut as the real adapter cuts them, and end checks as the test scripted them.

use super::{FakeFieldWatch, Shared};
use crate::lock;
use kx_module_api::Redacted;
use kx_module_api::ports::{
    FieldChange, FieldConfig, FieldEnds, FieldError, FieldKind, FieldRead, FieldRun, last_words,
    read_end,
};
use std::sync::{Arc, Mutex};

/// A live fake watch; dropping it stops the watch and its tells.
pub(super) struct FakeRun {
    pub(super) shared: Arc<Shared>,
    /// The watch's config, whose `read_chars` caps each read.
    pub(super) cfg: FieldConfig,
    /// The watch's number, which finds its callback.
    pub(super) id: usize,
}

impl FieldRun for FakeRun {
    fn kind(&self) -> FieldKind {
        lock(&self.shared.log).kind
    }

    fn before_cursor(&mut self, max_words: u8) -> Result<FieldRead, FieldError> {
        let mut log = lock(&self.shared.log);
        log.before_calls += 1;
        let told = FieldRead {
            kind: log.kind,
            text: None,
        };
        if !log.readable() {
            return Ok(told);
        }
        if let Some(error) = log.read_fail {
            return Err(error);
        }
        let kind = log.seen();
        let text = log.before.as_deref().filter(|_| kind.reads());
        let text = text.map(|t| {
            last_words(read_end(t, usize::from(self.cfg.read_chars)), max_words).to_owned()
        });
        Ok(FieldRead {
            kind,
            text: text.map(Redacted::new),
        })
    }

    fn ends_with(&mut self, text: &Redacted<String>) -> FieldEnds {
        let mut log = lock(&self.shared.log);
        log.ends_calls += 1;
        log.last_ends = Some(text.clone());
        let unsure = log.read_fail.is_some() || !self.cfg.fits(text.expose());
        if !log.readable() || unsure {
            let ends = (!log.readable()).then_some(false);
            return FieldEnds::new(log.kind, ends);
        }
        let kind = log.seen();
        match (kind.reads(), log.selected.is_empty()) {
            (false, _) => FieldEnds::new(kind, Some(false)),
            (true, false) => FieldEnds::selection(kind),
            (true, true) => FieldEnds::new(kind, log.ends),
        }
    }

    fn look(&mut self) -> Result<Option<FieldChange>, FieldError> {
        let mut log = lock(&self.shared.log);
        log.looks += 1;
        if let Some(error) = log.read_fail {
            return Err(error);
        }
        Ok(Some(FieldChange {
            kind: log.seen(),
            box_id: log.box_id,
        }))
    }

    fn nudge(&mut self) {
        lock(&self.shared.log).nudges += 1;
        let shared = Arc::clone(&self.shared);
        FakeFieldWatch { shared }.find();
    }

    fn hear_caret(&mut self, moved: Box<dyn Fn() + Send>) {
        lock(&self.shared.moves).push((self.id, moved));
    }
}

/// Takes the callback of watch `id` out of `of`, so it drops with the list unlocked.
fn take<T>(of: &Mutex<Vec<(usize, T)>>, id: usize) -> Option<T> {
    let mut of = lock(of);
    let at = of.iter().position(|(n, _)| *n == id)?;
    Some(of.remove(at).1)
}

impl Drop for FakeRun {
    fn drop(&mut self) {
        lock(&self.shared.log).stops += 1;
        let tells = take(&self.shared.tells, self.id);
        let moves = take(&self.shared.moves, self.id);
        drop((tells, moves));
    }
}
