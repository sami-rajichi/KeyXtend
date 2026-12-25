//! The new-version port: its gate, its ranges, and each job fault as the error the module logs.

use super::*;

fn ask() -> NewsAsk {
    NewsAsk {
        address: HttpsUrl::new("https://news.example/newest.json").unwrap(),
        max_bytes: *NewsAsk::MAX_BYTES.end(),
        wait_s: *NewsAsk::WAIT_S.start(),
        job_mb: *NewsAsk::JOB_MB.start(),
    }
}

#[test]
fn the_service_is_named_and_gated_by_the_network() {
    assert_eq!(NewsKey::ID.as_str(), "news");
    assert_eq!(NewsKey::CAPABILITY, Some(Capability::Network), "ADR-0111");
}

#[test]
fn the_look_now_ask_and_its_running_need_no_capability() {
    assert_eq!((LookNow::NAME, LookNow::CAPABILITY), ("look-now", None));
    assert_eq!((Looking::NAME, Looking::CAPABILITY), ("looking", None));
}

#[test]
fn a_look_lasts_its_three_waits_at_most() {
    for (wait_s, deadline_ms) in [(15, 45_000), (300, 900_000)] {
        assert_eq!(NewsAsk { wait_s, ..ask() }.deadline_ms(), deadline_ms);
    }
}

/// Puts one value of an ask out of its range.
type Change = fn(&mut NewsAsk);

#[test]
fn a_value_outside_its_range_is_refused_by_its_name() {
    assert_eq!(ask().check(), Ok(()));
    let cases: [(&str, Change); 6] = [
        ("max_bytes", |a| a.max_bytes = 0),
        ("max_bytes", |a| a.max_bytes = u32::MAX),
        ("wait_s", |a| a.wait_s = 0),
        ("wait_s", |a| a.wait_s = u16::MAX),
        ("job_mb", |a| a.job_mb = 0),
        ("job_mb", |a| a.job_mb = u32::MAX),
    ];
    for (name, change) in cases {
        let mut ask = ask();
        change(&mut ask);
        assert_eq!(ask.check(), Err(NewsError::Range(name)));
    }
}

#[test]
fn each_job_fault_has_its_error() {
    let cases = [
        (NewsFault::Redirect, NewsError::Host),
        (NewsFault::NotHttps, NewsError::Host),
        (NewsFault::Stall, NewsError::Late),
        (NewsFault::Net, NewsError::Net),
        (NewsFault::Server, NewsError::Server),
        (NewsFault::TooBig, NewsError::TooBig),
        (NewsFault::BadFile, NewsError::BadFile),
        (NewsFault::Internal, NewsError::Internal),
    ];
    for (fault, error) in cases {
        assert_eq!(NewsError::from(fault), error, "{fault:?}");
    }
}
