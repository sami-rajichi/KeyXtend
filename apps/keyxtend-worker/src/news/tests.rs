//! The news job over a scripted server: the version a good file names, each file, size, address, status and stall it
//! refuses, and the loop. None touches the network.

use super::*;
use kx_ipc::{NEWS_BYTES, STALL_S};
use kx_platform_net::fake::{Act, FakeHttp, Seen, Step};
use kx_platform_net::{Call, Head, Hop, NetError, Reply};

/// The address every test look reads, and one beside it.
const URL: &str = "https://news.example/newest.json";
const BESIDE: &str = "https://news.example/moved/newest.json";
/// The most bytes a test look reads.
const MAX: u32 = 64;
/// A good file.
const FILE: &[u8] = br#"{ "version": "1.2.3" }"#;

/// A look at `url`.
fn look(id: u32, url: &str) -> NewsAsk<'static> {
    NewsAsk::Look {
        id,
        url: Cow::Owned(url.to_owned()),
        max_bytes: MAX,
        stall_s: *STALL_S.start(),
    }
}

/// What a look at `URL` answers over `acts`, and every address it asked.
fn over(acts: impl IntoIterator<Item = Act>) -> (NewsReply, Vec<String>) {
    let http = FakeHttp::new(acts);
    let told = reply(&look(1, URL), &http);
    (told, http.seen().into_iter().map(|s| s.url).collect())
}

fn newest(id: u32) -> NewsReply {
    let version = AppVersion::new(1, 2, 3);
    NewsReply::Newest { id, version }
}

fn failed(fault: NewsFault) -> NewsReply {
    NewsReply::Failed { id: 1, fault }
}

#[test]
fn a_good_file_tells_its_version_from_one_plain_get() {
    let http = FakeHttp::new([Act::whole(FILE)]);
    assert_eq!(reply(&look(7, URL), &http), newest(7));
    let seen = Seen {
        url: URL.to_owned(),
        from: 0,
        stall_s: *STALL_S.start(),
    };
    assert_eq!(http.seen(), [seen], "asked once");
    assert!(http.called().is_empty(), "no call with headers or a body");
}

#[test]
fn a_later_file_with_more_in_it_still_tells_its_version() {
    let file = br#"{"note":["<b>"],"version":"1.2.3"}"#;
    assert_eq!(over([Act::whole(file)]).0, newest(1));
}

#[test]
fn a_file_that_names_no_plain_version_is_refused() {
    let files: [&[u8]; 14] = [
        b"",
        b"1.2.3",
        b"\"1.2.3\"",
        b"[\"1.2.3\"]",
        b"<html>version 1.2.3</html>",
        b"{}",
        br#"{"version":1}"#,
        br#"{"version":null}"#,
        br#"{"version":"v1.2.3"}"#,
        br#"{"version":"1.2.3-rc.1"}"#,
        br#"{"version":"1.2.3"} {}"#,
        br#"{"version":"1.2.3","version":"9.0.0"}"#,
        br#"{"version":"1.2.3""#,
        b"{\"version\":\"1.2.3\xff\"}",
    ];
    for file in files {
        let told = over([Act::whole(file)]).0;
        assert_eq!(told, failed(NewsFault::BadFile), "{file:?}");
    }
}

/// `FILE` filled with spaces to `len` bytes.
fn wide(len: u32) -> Vec<u8> {
    let mut file = FILE.to_vec();
    file.resize(usize::try_from(len).unwrap(), b' ');
    file
}

#[test]
fn a_file_over_the_asks_size_is_refused_by_its_head_or_by_its_bytes() {
    assert_eq!(over([Act::whole(&wide(MAX))]).0, newest(1), "at the size");
    let told = Act::Answer(
        Head::whole(wide(MAX + 1).len()),
        vec![Step::Fail(NetError::Net)],
    );
    assert_eq!(over([told]).0, failed(NewsFault::TooBig), "unread");
    let untold = Act::with(200, &wide(MAX + 1));
    assert_eq!(over([untold]).0, failed(NewsFault::TooBig), "as it comes");
    let most = usize::try_from(*NEWS_BYTES.end()).unwrap();
    let endless = Act::with(200, &vec![b' '; most * 4]);
    assert_eq!(over([endless]).0, failed(NewsFault::TooBig));
}

#[test]
fn only_the_asks_own_host_may_answer() {
    let (told, asked) = over([Act::moved(BESIDE), Act::whole(FILE)]);
    assert_eq!(told, newest(1), "moved on the same host");
    assert_eq!(asked, [URL, BESIDE]);
    let cases = [
        ("https://elsewhere.example/newest.json", NewsFault::Redirect),
        ("https://www.news.example/newest.json", NewsFault::Redirect),
        (
            "https://news.example.evil.example/newest.json",
            NewsFault::Redirect,
        ),
        ("http://news.example/newest.json", NewsFault::NotHttps),
    ];
    for (to, fault) in cases {
        let (told, asked) = over([Act::moved(to), Act::whole(FILE)]);
        assert_eq!(told, failed(fault), "{to}");
        assert_eq!(asked, [URL], "{to} is never asked");
    }
}

#[test]
fn a_missing_file_a_stall_and_no_connection_are_told_as_they_are() {
    let quiet = |step| Act::Answer(Head::whole(FILE.len()), vec![step]);
    let cases = [
        (Act::status(404), NewsFault::Server),
        (Act::status(500), NewsFault::Server),
        (Act::Fail(NetError::Net), NewsFault::Net),
        (Act::Fail(NetError::Stall), NewsFault::Stall),
        (quiet(Step::Quiet(u32::MAX)), NewsFault::Stall),
        (quiet(Step::Fail(NetError::Net)), NewsFault::Net),
        (Act::Fail(NetError::Internal), NewsFault::Internal),
    ];
    for (act, fault) in cases {
        let said = format!("{act:?}");
        assert_eq!(over([act]).0, failed(fault), "{said}");
    }
}

/// A client whose every request panics.
struct Boom;

impl Http for Boom {
    fn send(&self, _: &Hop<'_>) -> Result<Reply, NetError> {
        panic!("the test client panics");
    }

    fn deliver(&self, _: &Call<'_>) -> Result<Reply, NetError> {
        panic!("the news job sends no call");
    }
}

/// What the loop writes for `asks` over `http`, and how it ended.
fn looped(asks: &[NewsAsk<'_>], http: &dyn Http) -> (Vec<NewsReply>, Result<(), IpcError>) {
    let (mut input, mut out) = (Vec::new(), Vec::new());
    for ask in asks {
        ask.write(&mut input).unwrap();
    }
    let ended = run(&mut &input[..], &mut out, http);
    let mut told = &out[..];
    let replies = std::iter::from_fn(|| NewsReply::read(&mut told).ok()).collect();
    (replies, ended)
}

#[test]
fn the_loop_answers_each_look_until_goodbye() {
    let http = FakeHttp::new([Act::whole(FILE), Act::status(404)]);
    let asks = [look(4, URL), look(1, URL), NewsAsk::Bye, look(9, URL)];
    let (told, ended) = looped(&asks, &http);
    assert_eq!(told, [newest(4), failed(NewsFault::Server)]);
    assert_eq!((ended, http.seen().len()), (Ok(()), 2));
}

#[test]
fn a_panic_is_an_internal_fault_and_the_end_of_input_ends_the_loop() {
    let (told, ended) = looped(&[look(1, URL)], &Boom);
    assert_eq!(told, [failed(NewsFault::Internal)]);
    assert_eq!(ended, Ok(()));
}
