//! The start and the stop: the services behind their gates, the question once a run over any number of restarts, and an
//! answer saved as the module's own setting.

use kx_mod_news::{LOOK_KEY, MANIFEST, NewsModule};
use kx_module_api::ports::{CalendarKey, NewsKey, WebLinkKey};
use kx_module_api::{
    Capability, ModuleError, Notice, NoticeAnswered, ServiceError, ServiceKey, keys,
};
use toml::Value;

use crate::rig::{Fakes, MINE, NEWER, WAIT, bus, hear, next_key, start, stop};

#[test]
fn each_missing_gate_or_service_fails_the_start_and_reads_nothing() {
    for (cap, id) in [
        (Capability::Network, NewsKey::ID),
        (Capability::OpenLink, WebLinkKey::ID),
    ] {
        let fakes = Fakes::new(NEWER);
        let others = MANIFEST.capabilities.iter().copied();
        let left: Vec<_> = others.filter(|c| *c != cap).collect();
        let got = start(&mut NewsModule::new(MINE), &mut fakes.host(&left, "on"));
        let refused = ServiceError::NotGranted(id, cap);
        assert_eq!(got, Err(ModuleError::Service(refused)));
        assert!(fakes.news.asked().is_empty(), "{cap:?}");
    }
    let fakes = Fakes::new(NEWER);
    let mut host = fakes.host(MANIFEST.capabilities, "on");
    host.services.remove(&CalendarKey::ID);
    let missing = ServiceError::Missing(CalendarKey::ID);
    let got = start(&mut NewsModule::new(MINE), &mut host);
    assert_eq!(got, Err(ModuleError::Service(missing)));
    assert_eq!(fakes.news.asked(), []);
}

#[test]
fn it_asks_once_a_run_over_restarts_and_a_yes_on_the_banner_is_saved_and_looks() {
    let (fakes, mut module) = (Fakes::new(NEWER), NewsModule::new(MINE));
    let mut host = fakes.host(MANIFEST.capabilities, "ask");
    let (_ear, notices) = hear::<Notice>(&host);
    start(&mut module, &mut host).unwrap();
    let question = notices.recv_timeout(WAIT).unwrap();
    assert_eq!(question.key, keys::NEWS_ASK);
    stop(&mut module, &mut host);
    start(&mut module, &mut host).unwrap();
    assert!(fakes.news.asked().is_empty(), "nothing before a yes");
    let yes = NoticeAnswered::said(question, true);
    bus(&host).publish(&yes).unwrap();
    assert_eq!(next_key(&notices), keys::NEWS_NEWER, "no second question");
    stop(&mut module, &mut host);
    assert_eq!(host.sink.section()[LOOK_KEY], Value::from("on"));
    assert_eq!(fakes.news.asked().len(), 1);
}

#[test]
fn another_modules_answered_notice_is_not_ours() {
    let (fakes, mut module) = (Fakes::new(NEWER), NewsModule::new(MINE));
    let mut host = fakes.host(MANIFEST.capabilities, "off");
    start(&mut module, &mut host).unwrap();
    let theirs = Notice::plain(keys::NEWS_ASK);
    let yes = NoticeAnswered::said(theirs, true);
    bus(&host).publish(&yes).unwrap();
    stop(&mut module, &mut host);
    assert_eq!(fakes.news.asked(), []);
    assert_eq!(host.sink.section()[LOOK_KEY], Value::from("off"));
}
