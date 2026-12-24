//! The absent speech, cloud speech, model files, new-version look and session watch.

use super::{deaf, folder};
use crate::absent::{NoCloud, NoModels, NoNews, NoSession, NoSpeech};
use kx_module_api::Redacted;
use kx_module_api::ports::{
    CardId, CardUse, CheckAsk, CloudFault, CloudSpeech, FactsAsk, FetchAsk, Fingerprint, HttpsUrl,
    JobLimits, ModelError, ModelFiles, News, NewsAsk, NewsError, SessionError, SessionWatch,
    Speech, SpeechAsk, SpeechError, SpeechModel,
};
use kx_platform_fake::cloud_suite::{ask, key_test};

/// Limits no absent adapter reads.
const JOB: JobLimits = JobLimits {
    job_mb: 0,
    idle_min: 0,
    ask_ms: 0,
    load_s: 0,
    warm_s: 0,
    piece_wait_s: 0,
    restart_ms: 0,
    restart_max_ms: 0,
};

/// A model in the test folder.
fn model() -> SpeechModel {
    SpeechModel {
        file: Redacted::new(folder()),
        lang: "en".to_owned(),
        runner: String::new(),
        cpu_mb: 0,
    }
}

/// A dictation on that model.
fn dictation() -> SpeechAsk {
    SpeechAsk {
        job: JOB,
        model: Some(model()),
        card: None,
        threads: 0,
        piece_s: 0,
        pad_ms: 0,
        level_hz: 0,
        record_max_s: 0,
        silence_stop_s: None,
    }
}

/// A card check on that model.
fn check() -> CheckAsk {
    let card = CardUse {
        id: CardId::new("card0").unwrap(),
        need_mb: 0,
        margin_mb: 0,
    };
    CheckAsk {
        job: JOB,
        model: model(),
        card,
        threads: 0,
        clip: "en".to_owned(),
    }
}

#[test]
fn every_speech_ask_finds_no_worker_and_no_clip_shipped() {
    let facts = FactsAsk {
        job: JOB,
        file: Redacted::new(folder()),
        size_mb: 0,
    };
    assert_eq!(
        NoSpeech.open(dictation(), deaf()).err(),
        Some(SpeechError::Gone)
    );
    assert_eq!(NoSpeech.devices(&JOB).err(), Some(SpeechError::Gone));
    assert_eq!(NoSpeech.facts(&facts).err(), Some(SpeechError::Gone));
    assert_eq!(
        NoSpeech.check(check(), deaf()).err(),
        Some(SpeechError::Gone)
    );
    assert_eq!(NoSpeech.clips(), [""; 0]);
}

#[test]
fn every_cloud_ask_finds_no_worker() {
    assert_eq!(
        NoCloud.send(ask(&[1]), deaf()).err(),
        Some(CloudFault::Gone)
    );
    assert_eq!(NoCloud.test(key_test()), Err(CloudFault::Gone));
}

#[test]
fn no_model_file_is_listed_read_written_or_fetched() {
    let here = folder();
    let fetch = FetchAsk {
        job: JOB,
        links: Vec::new(),
        hosts: Vec::new(),
        file: Redacted::new(here.clone()),
        bytes: 0,
        print: Fingerprint::new([0; Fingerprint::BYTES]),
        min_free_mb: 0,
        stall_s: 0,
    };
    assert_eq!(NoModels.drives(), []);
    assert_eq!(NoModels.make(&here), Err(ModelError::Io));
    assert_eq!(NoModels.scan(&here, &[]).err(), Some(ModelError::Io));
    assert_eq!(NoModels.fingerprint(&here).err(), Some(ModelError::Io));
    assert_eq!(NoModels.fetch(fetch, deaf()).err(), Some(ModelError::Gone));
    assert_eq!(NoModels.remove(&here), Err(ModelError::Io));
}

#[test]
fn every_look_for_a_new_version_finds_no_worker() {
    let ask = NewsAsk {
        address: HttpsUrl::new("https://news.example/newest.json").unwrap(),
        max_bytes: 0,
        wait_s: 0,
        job_mb: 0,
    };
    assert_eq!(NoNews.look(&ask), Err(NewsError::Gone));
}

#[test]
fn no_session_change_is_heard() {
    assert_eq!(
        NoSession.watch(deaf()).err(),
        Some(SessionError::Unavailable)
    );
}
