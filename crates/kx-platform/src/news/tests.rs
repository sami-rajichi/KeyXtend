//! A look over a scripted worker: one job with the ask's own values, its version or its fault, a silent, lying or
//! missing worker, and a goodbye each time.

use super::*;
use crate::worker::fake::{Call, Hands, NewsAct, Script};
use kx_ipc::{IpcError, NewsFault};
use kx_module_api::ports::HttpsUrl;
use std::time::Duration;

/// The address every test look reads.
const URL: &str = "https://news.example/newest.json";
/// The version a good look reads.
const NEWEST: AppVersion = AppVersion::new(1, 2, 3);

fn ask() -> NewsAsk {
    NewsAsk {
        address: HttpsUrl::new(URL).unwrap(),
        max_bytes: 1_000,
        wait_s: 10,
        job_mb: 64,
    }
}

/// What a look over a worker doing `act` gives, and the script.
fn look(act: NewsAct) -> (Result<AppVersion, NewsError>, Script<NewsFrames>) {
    let script = Script::default();
    script.act(act);
    let news = WorkerNews::new(script.clone(), Arc::new(Hands::default()));
    (news.look(&ask()), script)
}

#[test]
fn a_look_sends_its_own_values_to_one_job_then_says_goodbye() {
    let (told, script) = look(NewsAct::Newest(NEWEST));
    assert_eq!(told, Ok(NEWEST));
    let launch = Launch {
        args: vec![NEWS_JOB.to_owned()],
        memory_mb: 64,
    };
    assert_eq!(script.launches(), [launch]);
    let asked = Look::Look {
        id: 1,
        url: Cow::Borrowed(URL),
        max_bytes: 1_000,
        stall_s: 10,
    };
    let within = Duration::from_secs(30);
    let want = [
        Call::News(asked),
        Call::Reply { within },
        Call::Bye,
        Call::Code { within },
        Call::End,
    ];
    assert_eq!(script.calls(), want, "three waits, then goodbye");
}

#[test]
fn each_fault_is_told_and_the_next_look_starts_a_fresh_job() {
    let script = Script::default();
    let news = WorkerNews::new(script.clone(), Arc::new(Hands::default()));
    for (fault, error) in [
        (NewsFault::Net, NewsError::Net),
        (NewsFault::BadFile, NewsError::BadFile),
    ] {
        script.act(NewsAct::Fail(fault));
        assert_eq!(news.look(&ask()), Err(error));
    }
    script.act(NewsAct::Newest(NEWEST));
    assert_eq!(news.look(&ask()), Ok(NEWEST), "no wait after a fault");
    assert_eq!(script.spawns(), 3);
}

#[test]
fn a_silent_lying_or_broken_worker_is_ended() {
    let stray = NewsReply::Newest {
        id: 9,
        version: NEWEST,
    };
    let cases = [
        (NewsAct::Silent, NewsError::Late),
        (NewsAct::Raw(stray), NewsError::Gone),
        (NewsAct::Broken(IpcError::BadMagic), NewsError::Gone),
        (NewsAct::Broken(IpcError::Closed), NewsError::Gone),
    ];
    for (act, error) in cases {
        let said = format!("{act:?}");
        let (told, script) = look(act);
        assert_eq!(told, Err(error), "{said}");
        assert_eq!(script.calls().last(), Some(&Call::End), "{said}");
    }
}

#[test]
fn a_worker_that_does_not_start_is_gone_and_the_next_look_tries_again() {
    let script = Script::default();
    script.refuse(1);
    script.act(NewsAct::Newest(NEWEST));
    let news = WorkerNews::new(script.clone(), Arc::new(Hands::default()));
    assert_eq!(news.look(&ask()), Err(NewsError::Gone));
    assert_eq!(news.look(&ask()), Ok(NEWEST));
    assert_eq!(script.tries(), 2);
}

#[test]
fn a_value_out_of_range_starts_nothing() {
    let script = Script::default();
    let news = WorkerNews::new(script.clone(), Arc::new(Hands::default()));
    let bad = NewsAsk { job_mb: 0, ..ask() };
    assert_eq!(news.look(&bad), Err(NewsError::Range("job_mb")));
    assert_eq!(script.tries(), 0);
}
