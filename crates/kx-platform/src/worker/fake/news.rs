//! The news job as the script fakes it: a version or a fault for each ask's id.

use super::{Call, Faked};
use crate::worker::{Heard, NewsFrames};
use kx_ipc::{AppVersion, IpcError, NewsAsk, NewsFault, NewsReply};

/// What the news worker does with the next ask; with none queued it fails inside.
#[derive(Clone, Debug)]
pub enum NewsAct {
    /// This version for the ask's id.
    Newest(AppVersion),
    /// A failure for the ask's id.
    Fail(NewsFault),
    /// This reply, whatever the ask's id.
    Raw(NewsReply),
    /// Nothing within the wait.
    Silent,
    /// A frame that could not be read.
    Broken(IpcError),
}

impl Faked for NewsFrames {
    type Act = NewsAct;

    fn usual() -> NewsAct {
        NewsAct::Fail(NewsFault::Internal)
    }

    fn note(ask: NewsAsk<'static>) -> Option<(u32, Call)> {
        match ask {
            NewsAsk::Bye => None,
            look @ NewsAsk::Look { id, .. } => Some((id, Call::News(look))),
        }
    }

    fn answer(act: NewsAct, id: u32) -> Heard<NewsReply> {
        match act {
            NewsAct::Newest(version) => Heard::Frame(Ok(NewsReply::Newest { id, version })),
            NewsAct::Fail(fault) => Heard::Frame(Ok(NewsReply::Failed { id, fault })),
            NewsAct::Raw(reply) => Heard::Frame(Ok(reply)),
            NewsAct::Silent => Heard::Late,
            NewsAct::Broken(e) => Heard::Frame(Err(e)),
        }
    }
}
