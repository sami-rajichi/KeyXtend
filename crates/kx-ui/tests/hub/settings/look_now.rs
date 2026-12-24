//! Settings' Look now (ADR-0111): it asks the news module, after the changes that wait are written and followed, and
//! its row says that the look runs until the module answered on the banner.

use super::{SetRig, en, id, one};
use crate::words;
use kx_module_api::Subscription;
use kx_module_api::ports::{Feature, FeatureState, LookNow, Looking};
use kx_ui::i18n::keys::SET_LOOKING;
use kx_ui::{Request, settings_acts as acts};
use serde_json::Value as Json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use toml::Value;

/// The asks for a look heard on the bus of `r`, whose news module runs.
fn asks(r: &SetRig) -> (Arc<AtomicUsize>, Vec<Subscription>) {
    let (bus, _sent, mut ears) = words::heard(&r.rig);
    let asks = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asks);
    let ear = bus.subscribe(move |_: &LookNow| {
        count.fetch_add(1, Ordering::SeqCst);
    });
    ears.push(ear.unwrap());
    let (id, state) = (id("news"), FeatureState::On);
    r.desk.post(vec![Feature { id, state }]);
    (asks, ears)
}

/// Presses the button.
fn press(r: &SetRig) -> bool {
    r.act(acts::PRESS, "news", "look_now", 0)
}

#[test]
fn it_asks_the_news_module_once_a_press_and_writes_nothing() {
    let r = SetRig::new();
    let (asks, _ears) = asks(&r);
    r.find("look_now");
    assert!(press(&r));
    assert_eq!(asks.load(Ordering::SeqCst), 1);
    assert!(press(&r));
    assert_eq!(asks.load(Ordering::SeqCst), 2);
    assert!(r.sent().is_empty(), "no write");
}

/// A write starts the module again, so an ask before that start would reach nobody.
#[test]
fn a_change_that_waits_is_written_and_followed_before_the_module_is_asked() {
    for taken in [true, false] {
        let r = SetRig::new();
        let (asks, _ears) = asks(&r);
        let (news, hub) = (id("news"), &r.rig.hub);
        r.find("look_now");
        let write = |word: &str| Request::SetValues {
            owner: news,
            values: one("look", Value::from(word)),
        };
        assert!(r.act(acts::FLIP, "news", "look", 0));
        assert!(press(&r));
        assert_eq!(r.sent(), [write("on")], "at once, not after the quiet");
        assert!(r.act(acts::FLIP, "news", "look", 0));
        assert!(press(&r));
        assert_eq!(r.sent(), [write("off")]);
        hub.settings_wrote(id("scroll"), true);
        hub.settings_wrote(news, taken);
        assert_eq!(asks.load(Ordering::SeqCst), 0, "one write is still out");
        hub.settings_wrote(news, taken);
        assert_eq!(asks.load(Ordering::SeqCst), 1, "both presses in one");
        hub.settings_wrote(news, taken);
        assert_eq!(asks.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn another_owners_change_is_written_too_and_holds_nothing_back() {
    let r = SetRig::new();
    let (asks, _ears) = asks(&r);
    assert!(r.act(acts::FLIP, "scroll", "stop_at_end", 0));
    assert!(press(&r));
    assert_eq!(asks.load(Ordering::SeqCst), 1);
    assert_eq!(r.sent().len(), 1);
}

#[test]
fn its_row_says_that_it_looks_until_the_module_is_done() {
    let r = SetRig::new();
    let (bus, _sent, _ears) = words::heard(&r.rig);
    assert_eq!(r.find("look_now")["note"], Json::Null);
    for (on, note) in [
        (true, Json::from(en().text(SET_LOOKING))),
        (false, Json::Null),
    ] {
        r.woken();
        bus.publish(&Looking { on }).unwrap();
        assert_eq!(r.woken(), 1, "{on}: drawn again");
        assert_eq!(r.row("look_now")["note"], note);
        assert_eq!(r.row("look")["note"], Json::Null, "its own row alone");
        bus.publish(&Looking { on }).unwrap();
        assert_eq!(r.woken(), 0, "{on}: nothing new");
    }
}

#[test]
fn a_window_opened_during_a_look_says_so_too() {
    let r = SetRig::new();
    let (bus, _sent, _ears) = words::heard(&r.rig);
    r.find("look_now");
    r.rig.hub.settings_close();
    r.woken();
    bus.publish(&Looking { on: true }).unwrap();
    assert_eq!(r.woken(), 0, "a closed window is not drawn");
    r.rig.hub.settings_open();
    assert_eq!(r.row("look_now")["note"], en().text(SET_LOOKING));
}
