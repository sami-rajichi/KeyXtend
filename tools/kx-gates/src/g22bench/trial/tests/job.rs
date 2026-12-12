//! Tests of one job's order: its takes, then the read of what it used while it still holds the model, then its end
//! when its host drops, then the wait for its worker to go.

use std::sync::{Arc, Mutex, PoisonError};

use kx_module_api::ports::{
    CardId, CardUse, CheckAsk, CheckDone, Device, FactsAsk, JobLimits, ModelFacts, Speech,
    SpeechAsk, SpeechError, SpeechNote, SpeechRun,
};
use kx_platform_fake::FakeSpeech;

use super::super::table::Used;
use super::super::{NO_CARD, in_job};
use super::used;
use crate::g22bench::rig::NOT_ENDED;

/// What happened, in order.
type Log = Arc<Mutex<Vec<&'static str>>>;

/// Adds `what` to `log`.
fn note(log: &Log, what: &'static str) {
    log.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(what);
}

/// A job's host: the fake speech service, logging when it drops, as the product's host ends its job then.
struct Host {
    fake: FakeSpeech,
    log: Log,
}

impl Speech for Host {
    fn open(
        &self,
        ask: SpeechAsk,
        tell: Box<dyn Fn(SpeechNote) + Send>,
    ) -> Result<Box<dyn SpeechRun>, SpeechError> {
        self.fake.open(ask, tell)
    }

    fn devices(&self, job: &JobLimits) -> Result<Vec<Device>, SpeechError> {
        self.fake.devices(job)
    }

    fn facts(&self, ask: &FactsAsk) -> Result<ModelFacts, SpeechError> {
        self.fake.facts(ask)
    }

    fn check(
        &self,
        ask: CheckAsk,
        tell: Box<dyn Fn(SpeechNote) + Send>,
    ) -> Result<CheckDone, SpeechError> {
        self.fake.check(ask, tell)
    }

    fn clips(&self) -> Vec<String> {
        self.fake.clips()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        note(&self.log, "ended");
    }
}

/// One job on `card` or the processor whose takes the card `served`, and whose worker is `gone` once it ends; what it
/// gave, and the order of its steps.
fn job(
    card: Option<&CardId>,
    served: bool,
    gone: bool,
) -> (Result<Used, String>, Vec<&'static str>) {
    let log = Log::default();
    let host = Host {
        fake: FakeSpeech::new(),
        log: Arc::clone(&log),
    };
    let go = |_: &dyn Speech, _: Option<CardUse>| {
        note(&log, "takes");
        Ok(((), served))
    };
    let read = |on_card: bool| {
        note(&log, if on_card { "read card" } else { "read" });
        Ok(used((1_000, 1_100), on_card.then_some(900)))
    };
    let ended = || {
        note(&log, "waited");
        gone
    };
    let got = in_job(host, card, go, read, ended).map(|((), used)| used);
    let order = log.lock().unwrap_or_else(PoisonError::into_inner).clone();
    (got, order)
}

#[test]
fn what_a_job_used_is_read_after_its_takes_and_before_it_ends() {
    let card = CardId::new("Vulkan1").expect("a card id");
    let (got, order) = job(Some(&card), true, true);
    assert_eq!(got.map(|u| u.card_mb), Ok(Some(900)));
    assert_eq!(order, ["takes", "read card", "ended", "waited"]);
}

#[test]
fn takes_the_card_did_not_serve_are_refused_unread_and_the_job_still_ends() {
    let card = CardId::new("Vulkan1").expect("a card id");
    let (got, order) = job(Some(&card), false, true);
    assert_eq!(got, Err(NO_CARD.to_owned()));
    assert_eq!(order, ["takes", "ended", "waited"]);
}

#[test]
fn a_processor_job_reads_no_card_and_a_job_whose_worker_stays_is_an_error() {
    let (got, order) = job(None, false, true);
    assert_eq!(got.map(|u| u.card_mb), Ok(None));
    assert_eq!(order, ["takes", "read", "ended", "waited"]);
    let (got, _) = job(None, false, false);
    assert_eq!(got, Err(NOT_ENDED.to_owned()));
}
