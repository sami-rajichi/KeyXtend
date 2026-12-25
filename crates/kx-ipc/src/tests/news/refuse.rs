//! Each news refusal, writing and reading: an address outside `https`'s rule, a reply size or stall time out of range,
//! an unknown fault, a length past its kind, and a goodbye with an id.

use super::*;
use IpcError::{BadField, Inconsistent, TooLong};

/// Addresses no look may read.
const BAD_URLS: [&str; 9] = [
    "http://news.example/newest.json",
    "news.example/newest.json",
    "https://",
    "https://me@news.example/newest.json",
    "https://news.example/newest.json#top",
    "https://NEWS.example/newest.json",
    "https://127.0.0.1/newest.json",
    "https://.news.example/newest.json",
    "https://news.example/a b",
];

/// Checks that writing `ask` is refused with `err` and writes nothing.
fn refused(ask: &NewsAsk, err: IpcError) {
    let mut out = Vec::new();
    assert_eq!(ask.write(&mut out), Err(err), "{ask:?}");
    assert_eq!(out, b"");
}

/// A look's payload.
fn payload(url: &str, max_bytes: u32, stall_s: u16) -> Vec<u8> {
    let len = u16::try_from(url.len()).unwrap().to_le_bytes();
    [
        &len[..],
        url.as_bytes(),
        &max_bytes.to_le_bytes(),
        &stall_s.to_le_bytes(),
    ]
    .concat()
}

/// What reading a look of these fields gives.
fn read(url: &str, max_bytes: u32, stall_s: u16) -> Result<(), IpcError> {
    let bytes = frame(Kind::NewsLook, 1, &payload(url, max_bytes, stall_s));
    read_news_ask(&mut &bytes[..])
}

#[test]
fn an_address_outside_the_https_rule_is_refused_both_ways() {
    let (max, stall) = (*NEWS_BYTES.end(), *STALL_S.start());
    assert_eq!(read(URL, max, stall), Ok(()));
    for url in BAD_URLS {
        refused(&look(url, max), BadField);
        assert_eq!(read(url, max, stall), Err(BadField), "{url}");
    }
    let long = format!("{URL}?{}", "a".repeat(MAX_URL_BYTES));
    refused(&look(&long, max), TooLong);
    refused(&look("", max), Inconsistent);
}

#[test]
fn a_size_or_stall_out_of_range_is_refused_both_ways() {
    let stall = *STALL_S.start();
    for max in [0, *NEWS_BYTES.end() + 1, u32::MAX] {
        refused(&look(URL, max), BadField);
        assert_eq!(read(URL, max, stall), Err(BadField), "{max}");
    }
    for stall_s in [0, stall - 1, *STALL_S.end() + 1] {
        assert_eq!(read(URL, 1, stall_s), Err(BadField), "{stall_s}");
    }
}

#[test]
fn an_unknown_fault_a_wrong_length_or_a_goodbye_with_an_id_is_refused() {
    let next = u8::try_from(NewsFault::ALL.len() + 1).unwrap();
    for byte in [0, next, u8::MAX] {
        let bytes = frame(Kind::NewsFailed, 1, &[byte]);
        assert_eq!(read_news_reply(&mut &bytes[..]), Err(BadField), "{byte}");
    }
    let short = frame(Kind::NewsFound, 1, &[0; 5]);
    assert_eq!(read_news_reply(&mut &short[..]), Err(Inconsistent));
    let long = frame(Kind::NewsFound, 1, &[0; 7]);
    assert_eq!(read_news_reply(&mut &long[..]), Err(TooLong));
    let bye = frame(Kind::NewsBye, 5, &[]);
    assert_eq!(read_news_ask(&mut &bye[..]), Err(Inconsistent));
}

#[test]
fn a_length_past_its_kind_is_refused_before_the_payload() {
    let plenty = u64::try_from(READ_CHUNK).unwrap();
    for &kind in news_ask::KINDS.iter().chain(news_reply::KINDS) {
        let over = u32::try_from(*kind.lens().end() + 1).unwrap();
        let read: Reader = if news_ask::KINDS.contains(&kind) {
            read_news_ask
        } else {
            read_news_reply
        };
        for len in [over, u32::MAX] {
            let raw = head(MAGIC, VERSION, kind.code(), 0, len);
            let mut r = Counted::new((&raw[..]).chain(io::repeat(0).take(plenty)));
            assert_eq!(read(&mut r), Err(TooLong), "{kind:?} {len}");
            assert_eq!(r.taken, HEADER_LEN);
        }
    }
}
