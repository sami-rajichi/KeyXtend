//! When an ask in the lent paste's property test must paste: right after our own copy or a picture with no lend
//! running, or while a lend waits only for its DIB, whose PNG then goes back alone first.

use kx_module_api::Clock;
use kx_module_api::ports::ClipPart;
use kx_platform_fake::WriteKind;
use proptest::prelude::*;

use super::Run;
use super::steps::{OURS, Step};
use crate::actor::lend::Lend;
use crate::fixture::{image, text};

/// Whether our own copy or a picture came with nothing since, and whether a busy read is still due.
#[derive(Default)]
pub(super) struct Ready {
    fresh: bool,
    busy: bool,
}

/// What a step's ask must do: paste, and first put a PNG back alone when a DIB wait was under way.
#[derive(Clone, Copy)]
pub(super) struct Must {
    paste: bool,
    png: bool,
}

impl Run {
    /// What `step` must do, seen before it; an insert or a busy read still due may keep an ask from pasting.
    pub(super) fn must(&self, step: &Step) -> Must {
        let now = self.rig.fakes.clock.now();
        let lent = &self.rig.actor.lent;
        let waiting = matches!(lent, Lend::Gap { until, .. } if now >= *until);
        let ask = matches!(step, Step::Lend) && !self.inserting();
        let fresh = self.ready.fresh && lent.idle();
        Must {
            paste: ask && !self.ready.busy && (waiting || fresh),
            png: ask && waiting,
        }
    }

    /// Checks the step did what `must` says, given the pastes and writes before it.
    pub(super) fn did(
        &self,
        must: Must,
        pastes: usize,
        writes: usize,
    ) -> Result<(), TestCaseError> {
        prop_assert!(
            !must.paste || self.rig.pastes().len() == pastes + 1,
            "a free lend right after our own copy or a picture, or during a DIB wait, pastes"
        );
        let first = self.rig.fakes.writer.writes().get(writes).cloned();
        prop_assert!(
            !must.png || first == Some(vec![image()]),
            "a lend during a DIB wait puts the PNG back alone first"
        );
        Ok(())
    }

    /// Checks our own copy is never kept and goes back only hidden, then notes whether our own copy or a picture came
    /// with nothing since, and whether a busy read is still due, as the next read takes it.
    pub(super) fn ours(
        &mut self,
        step: &Step,
        writes: usize,
        takes: usize,
    ) -> Result<(), TestCaseError> {
        let kept = self.titles().iter().any(|t| t == OURS);
        prop_assert!(!kept, "our own copy is never kept");
        let (now, kinds) = (
            self.rig.fakes.writer.writes(),
            self.rig.fakes.writer.kinds(),
        );
        let shown =
            |(p, k): (&Vec<ClipPart>, &WriteKind)| *p == [text(OURS)] && *k != WriteKind::Marked;
        prop_assert!(
            !now.iter().zip(&kinds).any(shown),
            "our own copy goes back only hidden"
        );
        let read = self.rig.fakes.clip.takes() > takes;
        let busy = &mut self.ready.busy;
        *busy = (*busy || matches!(step, Step::Busy)) && !read;
        let quiet = !step.notes() && now.len() == writes;
        let still = quiet && !matches!(step, Step::Insert | Step::Delete);
        let fresh = &mut self.ready.fresh;
        *fresh = matches!(step, Step::Own | Step::Picture) || (*fresh && still);
        Ok(())
    }
}
