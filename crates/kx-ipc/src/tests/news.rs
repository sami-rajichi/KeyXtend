//! The news frames, both directions: the wire layout, round trips, ids, each job reading only its own kinds and cut
//! frames. Refusals and properties have their own files.

mod props;
mod refuse;

use super::*;
use crate::news::{ask as news_ask, reply as news_reply, wire as news_wire};
use crate::{
    AppVersion, FetchAsk, FetchNote, MAX_URL_BYTES, NEWS_BYTES, NetAsk, NetNote, NewsAsk,
    NewsFault, NewsReply, PickAsk, PickReply, RecordAsk, RecordNote, STALL_S, VaultAsk, VaultReply,
    VoiceAsk, VoiceNote,
};

/// The address a test look reads.
const URL: &str = "https://news.example/newest.json";

fn news_ask_bytes(ask: &NewsAsk) -> Vec<u8> {
    let mut out = Vec::new();
    ask.write(&mut out).unwrap();
    out
}

fn news_reply_bytes(reply: &NewsReply) -> Vec<u8> {
    let mut out = Vec::new();
    reply.write(&mut out).unwrap();
    out
}

fn read_news_ask(r: &mut dyn Read) -> Result<(), IpcError> {
    NewsAsk::read(r).map(drop)
}

fn read_news_reply(r: &mut dyn Read) -> Result<(), IpcError> {
    NewsReply::read(r).map(drop)
}

/// A look at `url` that reads at most `max_bytes`.
fn look(url: &str, max_bytes: u32) -> NewsAsk<'_> {
    NewsAsk::Look {
        id: 1,
        url: Cow::Borrowed(url),
        max_bytes,
        stall_s: *STALL_S.start(),
    }
}

fn every_news_ask() -> Vec<NewsAsk<'static>> {
    vec![
        look(URL, *NEWS_BYTES.start()),
        look(URL, *NEWS_BYTES.end()),
        NewsAsk::Bye,
    ]
}

fn every_news_reply() -> Vec<NewsReply> {
    let newest = NewsReply::Newest {
        id: 2,
        version: AppVersion::new(1, 0, u16::MAX),
    };
    let faults = NewsFault::ALL.iter();
    let failed = faults.map(|&fault| NewsReply::Failed { id: 3, fault });
    std::iter::once(newest).chain(failed).collect()
}

#[test]
fn a_look_and_its_answers_are_little_endian_after_their_kinds() {
    let ask = look("https://a.b/c", 0x0201);
    let want = b"KXIP\x01\x4f\x01\0\0\0\x15\0\0\0\x0d\0https://a.b/c\x01\x02\0\0\x05\0";
    assert_eq!(news_ask_bytes(&ask), want);
    assert_eq!(
        news_ask_bytes(&NewsAsk::Bye),
        b"KXIP\x01\x50\0\0\0\0\0\0\0\0"
    );
    let newest = NewsReply::Newest {
        id: 2,
        version: AppVersion::new(1, 2, 0x0403),
    };
    let want = b"KXIP\x01\x51\x02\0\0\0\x06\0\0\0\x01\0\x02\0\x03\x04";
    assert_eq!(news_reply_bytes(&newest), want);
    let failed = NewsReply::Failed {
        id: 3,
        fault: NewsFault::Redirect,
    };
    assert_eq!(
        news_reply_bytes(&failed),
        b"KXIP\x01\x52\x03\0\0\0\x01\0\0\0\x01"
    );
}

#[test]
fn each_news_frame_round_trips_and_names_its_look() {
    for ask in every_news_ask() {
        assert_eq!(NewsAsk::read(&mut &news_ask_bytes(&ask)[..]), Ok(ask));
    }
    for reply in every_news_reply() {
        let bytes = news_reply_bytes(&reply);
        assert_eq!(NewsReply::read(&mut &bytes[..]), Ok(reply));
    }
    let ids: Vec<u32> = every_news_ask().iter().map(NewsAsk::id).collect();
    assert_eq!(ids, [1, 1, 0]);
    let ids: Vec<u32> = every_news_reply().iter().map(NewsReply::id).collect();
    assert_eq!(ids[..2], [2, 3]);
}

#[test]
fn the_longest_address_fills_its_cap_and_round_trips() {
    let url = format!("{URL}?{}", "a".repeat(MAX_URL_BYTES - URL.len() - 1));
    let ask = look(&url, *NEWS_BYTES.end());
    let bytes = news_ask_bytes(&ask);
    assert_eq!(bytes.len(), HEADER_LEN + news_wire::LOOK_MOST);
    assert_eq!(NewsAsk::read(&mut &bytes[..]), Ok(ask));
}

#[test]
fn a_cut_news_frame_is_short_and_an_empty_stream_closed() {
    let asks = every_news_ask();
    let asks = asks
        .iter()
        .map(|a| (news_ask_bytes(a), read_news_ask as Reader));
    let replies = every_news_reply();
    let replies = replies
        .iter()
        .map(|r| (news_reply_bytes(r), read_news_reply as Reader));
    for (bytes, read) in asks.chain(replies) {
        assert_eq!(read(&mut &bytes[..0]), Err(IpcError::Closed));
        for cut in 1..bytes.len() {
            let got = read(&mut &bytes[..cut]);
            assert_eq!(got, Err(IpcError::Short), "cut at {cut}");
        }
    }
}

#[test]
fn each_news_frame_is_refused_by_every_other_reader() {
    let others: [Reader; 14] = [
        read_ask,
        read_reply,
        |r| VaultAsk::read(r).map(drop),
        |r| VaultReply::read(r).map(drop),
        |r| VoiceAsk::read(r).map(drop),
        |r| VoiceNote::read(r).map(drop),
        |r| FetchAsk::read(r).map(drop),
        |r| FetchNote::read(r).map(drop),
        |r| NetAsk::read(r).map(drop),
        |r| NetNote::read(r).map(drop),
        |r| RecordAsk::read(r).map(drop),
        |r| RecordNote::read(r).map(drop),
        |r| PickAsk::read(r).map(drop),
        |r| PickReply::read(r).map(drop),
    ];
    let asks: Vec<_> = every_news_ask().iter().map(news_ask_bytes).collect();
    let replies: Vec<_> = every_news_reply().iter().map(news_reply_bytes).collect();
    for bytes in asks.iter().chain(&replies) {
        for read in others {
            assert_eq!(read(&mut &bytes[..]), Err(IpcError::BadKind));
        }
    }
    for bytes in &asks {
        assert_eq!(read_news_reply(&mut &bytes[..]), Err(IpcError::BadKind));
    }
    for bytes in &replies {
        assert_eq!(read_news_ask(&mut &bytes[..]), Err(IpcError::BadKind));
    }
}
