//! The session's watch, which stops a dictation as the session locks or sleeps (edge case 14): started with the actor,
//! and again as the microphone opens when the system could not give it before.

use std::sync::Arc;

use kx_module_api::ports::SessionRun;

use super::{Actor, Back, Job, Msg};

impl Actor {
    /// Starts the watch in a job unless one runs; its notes, and the watch itself, come to the inbox.
    pub(super) fn watch_session(&self) {
        if self.session.is_some() {
            return;
        }
        let (watch, back) = (Arc::clone(&self.ports.session), self.ports.back.clone());
        let notes = back.clone();
        let tell = Box::new(move |note| drop(notes.send(Msg::Session(note))));
        let job: Job = Box::new(move || match watch.watch(tell) {
            // Only a stopped actor misses it, and the watch then ends as it drops.
            Ok(run) => drop(back.send(Msg::Back(Back::Watched(run)))),
            Err(error) => tracing::warn!(%error, "the session cannot be watched"),
        });
        if !(self.ports.spawn)(job) {
            tracing::warn!("the session's watch could not start");
        }
    }

    /// Keeps the watch `run`; one that came twice replaces the first, which then ends.
    pub(super) fn watched(&mut self, run: Box<dyn SessionRun>) {
        self.session = Some(run);
    }
}
