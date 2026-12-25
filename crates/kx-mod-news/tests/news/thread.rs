//! The module on its own thread: the button in Settings looks off that thread, a held look holds neither the actor nor
//! the stop and tells nothing after it, a press outlives a restart, and a look that panics tells the user the module
//! failed.

use std::any::Any;
use std::panic;
use std::sync::mpsc;
use std::sync::{Arc, Once};
use std::thread;

use kx_mod_news::{MANIFEST, NewsModule, Table};
use kx_module_api::ports::{AppVersion, LookNow, Looking, News, NewsAsk, NewsError};
use kx_module_api::{Notice, NoticeAnswered, keys};

use crate::rig::{Fakes, MINE, NEWER, WAIT, bus, hear, host_of, next_key, start, stop};

#[test]
fn the_button_looks_and_the_banners_button_opens_the_page() {
    let (fakes, mut module) = (Fakes::new(NEWER), NewsModule::new(MINE));
    let mut host = fakes.host(MANIFEST.capabilities, "off");
    let (_ear, notices) = hear::<Notice>(&host);
    start(&mut module, &mut host).unwrap();
    bus(&host).publish(&LookNow).unwrap();
    let news = notices.recv_timeout(WAIT).unwrap();
    assert_eq!(news.key, keys::NEWS_NEWER);
    let open = NoticeAnswered::said(news, true);
    bus(&host).publish(&open).unwrap();
    assert!(fakes.web.wait_opened(1, WAIT));
    assert_eq!(fakes.web.opened(), [Table::shipped().unwrap().page]);
    fakes.news.set(Err(NewsError::Net));
    bus(&host).publish(&LookNow).unwrap();
    assert_eq!(next_key(&notices), keys::NEWS_UNREACHED);
    stop(&mut module, &mut host);
}

#[test]
fn a_held_look_holds_neither_the_actor_nor_the_stop_and_tells_nothing_after_it() {
    let (fakes, mut module) = (Fakes::new(NEWER), NewsModule::new(MINE));
    let mut host = fakes.host(MANIFEST.capabilities, "ask");
    let (_ear, notices) = hear::<Notice>(&host);
    fakes.news.hold(true);
    start(&mut module, &mut host).unwrap();
    assert_eq!(next_key(&notices), keys::NEWS_ASK);
    bus(&host).publish(&LookNow).unwrap();
    assert!(fakes.news.wait_asked(1, WAIT), "the page is slow");
    let stopped = thread::scope(|s| {
        let (done, stopping) = mpsc::channel();
        s.spawn(move || {
            stop(&mut module, &mut host);
            drop(module);
            let _ = done.send(());
        });
        let stopped = stopping.recv_timeout(WAIT);
        fakes.news.hold(false);
        stopped
    });
    assert_eq!(stopped, Ok(()), "the stop waited on the look");
    assert!(fakes.news.wait_left(1, WAIT));
    assert!(notices.try_recv().is_err(), "nothing after the stop");
}

/// The kernel restarts the module at each change of `[news]`, which leaves the running look behind.
#[test]
fn a_press_is_answered_once_by_the_start_after_a_restart() {
    let (fakes, mut module) = (Fakes::new(NEWER), NewsModule::new(MINE));
    let mut host = fakes.host(MANIFEST.capabilities, "off");
    let (_ear, notices) = hear::<Notice>(&host);
    let (_eye, looking) = hear::<Looking>(&host);
    let next = || looking.recv_timeout(WAIT).unwrap().on;
    start(&mut module, &mut host).unwrap();
    fakes.news.hold(true);
    bus(&host).publish(&LookNow).unwrap();
    assert!(next(), "the press");
    assert!(fakes.news.wait_asked(1, WAIT));
    stop(&mut module, &mut host);
    assert!(!next(), "the stop");
    start(&mut module, &mut host).unwrap();
    assert!(next(), "the start after it");
    assert!(fakes.news.wait_asked(2, WAIT), "it looks again");
    fakes.news.hold(false);
    assert_eq!(next_key(&notices), keys::NEWS_NEWER);
    assert!(!next(), "answered");
    assert!(fakes.news.wait_left(2, WAIT));
    stop(&mut module, &mut host);
    assert!(notices.try_recv().is_err(), "answered once");
}

/// The payload of a panic the test plans; the panic hook prints nothing for it.
struct Planned;

/// Hushes planned panics for the whole test binary, once.
fn hush() {
    static HUSH: Once = Once::new();
    HUSH.call_once(|| {
        let usual = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if !<dyn Any + Send>::is::<Planned>(info.payload()) {
                usual(info);
            }
        }));
    });
}

/// A look that panics, as a platform bug would.
struct Broken;

impl News for Broken {
    fn look(&self, _: &NewsAsk) -> Result<AppVersion, NewsError> {
        panic::panic_any(Planned)
    }
}

#[test]
fn a_look_that_panics_tells_the_user_that_the_module_failed() {
    hush();
    let (fakes, mut module) = (Fakes::new(NEWER), NewsModule::new(MINE));
    let mut host = host_of(
        Arc::new(Broken),
        fakes.web.clone(),
        MANIFEST.capabilities,
        "on",
    );
    let (_ear, notices) = hear::<Notice>(&host);
    let (_eye, looking) = hear::<Looking>(&host);
    start(&mut module, &mut host).unwrap();
    assert_eq!(next_key(&notices), keys::MODULE_FAILED);
    let off = Looking { on: false };
    assert_eq!(looking.recv_timeout(WAIT), Ok(off), "no look runs on");
    stop(&mut module, &mut host);
    assert!(notices.try_recv().is_err(), "told once");
}
