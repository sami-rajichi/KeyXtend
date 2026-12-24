//! Has the banner show the notice that a pose names, word for word as the app raises it. No module stops, nothing is looked
//! for and no other copy is installed: only the notice is made up.

use super::beside::Note;
use super::pose::Poses;
use kx_module_api::{Notice, NoticeAsk, keys};
use kx_ui::Hub;
use std::sync::Arc;

/// `note` as the module that raises it does.
fn notice(note: Note) -> Notice {
    let (ask, plain) = match note {
        Note::News => (
            &NoticeAsk::YES_NO_SKIP,
            Notice::about(keys::NEWS_ASK, kx_mod_news::ID),
        ),
        Note::Simple => (
            &NoticeAsk::GOT_IT_NO_MORE,
            Notice::plain(keys::SIMPLE_INSTALLED),
        ),
        Note::Stopped => return Notice::about(keys::MODULE_FAILED, kx_mod_scroll::ID),
    };
    Notice {
        ask: Some(ask),
        ..plain
    }
}

/// Has the banner of `hub` show the notice of each pose of `poses` that names one.
pub fn follow(poses: &Poses, hub: Arc<Hub>) {
    poses.hear(Box::new(move |pose| {
        if let Some(note) = pose.beside.note {
            hub.notice(notice(note));
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_stopped_tool_offers_another_try_and_the_others_ask() {
        let asks = [Note::News, Note::Simple, Note::Stopped].map(|n| notice(n).ask.is_some());
        assert_eq!(asks, [true, true, false]);
        assert_eq!(notice(Note::Stopped).module, Some(kx_mod_scroll::ID));
    }
}
