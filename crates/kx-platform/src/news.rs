//! `News` (ADR-0111): each look runs in a `news` job of its own, capped at the ask's memory, which says goodbye once it
//! answered. Nothing of it stays between two looks.

use crate::worker::{Host, Launch, Lost, NEVER_IDLE_S, NewsFrames, Spawner, Times};
use kx_ipc::{NEWS_JOB, NewsAsk as Look, NewsReply};
use kx_module_api::Clock;
use kx_module_api::ports::{AppVersion, News, NewsAsk, NewsError};
use std::borrow::Cow;
use std::sync::Arc;

/// Looks through jobs the spawner `S` starts.
pub struct WorkerNews<S: Spawner<NewsFrames>> {
    spawner: Arc<S>,
    clock: Arc<dyn Clock>,
}

impl<S: Spawner<NewsFrames>> WorkerNews<S> {
    /// Looks whose jobs `spawner` starts and read the time from `clock`.
    #[must_use]
    pub fn new(spawner: S, clock: Arc<dyn Clock>) -> Self {
        Self {
            spawner: Arc::new(spawner),
            clock,
        }
    }
}

impl<S: Spawner<NewsFrames>> News for WorkerNews<S> {
    fn look(&self, ask: &NewsAsk) -> Result<AppVersion, NewsError> {
        ask.check()?;
        let (spawner, clock) = (Arc::clone(&self.spawner), Arc::clone(&self.clock));
        let mut host: Host<S, NewsFrames> = Host::new(spawner, clock, times(ask), launch(ask));
        let look = |id| {
            Ok(Look::Look {
                id,
                url: Cow::Owned(ask.address.expose().to_owned()),
                max_bytes: ask.max_bytes,
                stall_s: ask.wait_s,
            })
        };
        host.call(look, |reply| {
            Some(match reply {
                NewsReply::Newest { version, .. } => Ok(version),
                NewsReply::Failed { fault, .. } => Err(fault.into()),
            })
        })
    }
}

impl From<Lost> for NewsError {
    fn from(lost: Lost) -> Self {
        match lost {
            Lost::Late => Self::Late,
            Lost::Gone | Lost::Down { .. } => Self::Gone,
        }
    }
}

/// The news job capped at the ask's memory.
fn launch(ask: &NewsAsk) -> Launch {
    Launch {
        args: vec![NEWS_JOB.to_owned()],
        memory_mb: ask.job_mb,
    }
}

/// The look's times: one job serves one look, so it never idles and never starts again.
fn times(ask: &NewsAsk) -> Times {
    Times {
        deadline_ms: ask.deadline_ms(),
        idle_s: NEVER_IDLE_S,
        restart_ms: 0,
        restart_max_ms: 0,
    }
}

#[cfg(test)]
mod tests;
