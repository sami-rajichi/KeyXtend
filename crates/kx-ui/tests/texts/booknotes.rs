//! The banner's notices that the book's pictures show (`qmltest/fixtures/booknotes.js`), as the hub words them in each
//! language: the question about new versions, what the simple way lacks, and a tool that stopped. The copy that is filmed
//! raises the same ones (`apps/keyxtend/src/posed/banner.rs`), whose test holds its words to these.

use crate::qml::{HEAD, LANGS, fixture, hub, var};
use kx_module_api::{ModuleId, Notice, NoticeAsk, keys};
use serde_json::{Map, Value};

/// The fixture's file name.
pub const FILE: &str = "booknotes.js";
/// The modules that raise a question and that stop.
const NEWS: ModuleId = ModuleId::new("news");
const SCROLL: ModuleId = ModuleId::new("scroll");

/// Each notice by the picture tool's name for it.
fn notes() -> [(&'static str, Notice); 3] {
    let news = Notice {
        ask: Some(&NoticeAsk::YES_NO_SKIP),
        ..Notice::about(keys::NEWS_ASK, NEWS)
    };
    let simple = Notice {
        ask: Some(&NoticeAsk::GOT_IT_NO_MORE),
        ..Notice::plain(keys::SIMPLE_INSTALLED)
    };
    let stopped = Notice::about(keys::MODULE_FAILED, SCROLL);
    [("news", news), ("simple", simple), ("stopped", stopped)]
}

/// Every notice in language `tag`, as the banner takes it.
fn told(tag: &str) -> Value {
    let (hub, _host) = hub(tag);
    let one = |(name, notice): (&str, Notice)| {
        hub.notice(notice);
        let shown = hub.take_notices();
        let shown = serde_json::to_value(&shown[0]).expect("the notice is JSON");
        (name.to_owned(), shown)
    };
    Value::Object(notes().into_iter().map(one).collect())
}

#[test]
fn the_book_notes_fixture_matches_the_hub() {
    let all: Map<_, _> = LANGS.iter().map(|t| ((*t).to_owned(), told(t))).collect();
    let text = format!("{HEAD}{}", var("notes", &Value::Object(all), true));
    fixture(FILE.to_owned(), &text);
}
