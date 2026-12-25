//! News properties: what is written reads back, and any bytes are refused cleanly, within the frame and the caps.

use super::*;
use crate::tests::props::check_bounded;
use proptest::prelude::*;

/// The longest junk a case reads.
const MAX_JUNK_BYTES: usize = 256;
/// Addresses `https`'s rule takes.
const GOOD_URL: &str = "https://[a-z]{1,8}(\\.[a-z]{1,8}){1,2}/[a-z/.]{0,16}";

fn a_news_ask() -> impl Strategy<Value = NewsAsk<'static>> {
    let look = (any::<u32>(), GOOD_URL, NEWS_BYTES, STALL_S);
    let look = look.prop_map(|(id, url, max_bytes, stall_s)| NewsAsk::Look {
        id,
        url: Cow::Owned(url),
        max_bytes,
        stall_s,
    });
    prop_oneof![look, Just(NewsAsk::Bye)]
}

fn a_news_reply() -> impl Strategy<Value = NewsReply> {
    let version = any::<(u16, u16, u16)>().prop_map(|(a, b, c)| AppVersion::new(a, b, c));
    let fault = prop::sample::select(NewsFault::ALL);
    prop_oneof![
        (any::<u32>(), version).prop_map(|(id, version)| NewsReply::Newest { id, version }),
        (any::<u32>(), fault).prop_map(|(id, fault)| NewsReply::Failed { id, fault }),
    ]
}

proptest! {
    #[test]
    fn news_frames_round_trip_and_end_at_their_frame(ask in a_news_ask(), reply in a_news_reply()) {
        let bytes = news_ask_bytes(&ask);
        let mut r = Counted::new(&bytes[..]);
        prop_assert_eq!(NewsAsk::read(&mut r), Ok(ask));
        prop_assert_eq!(r.taken, bytes.len());
        let bytes = news_reply_bytes(&reply);
        let mut r = Counted::new(&bytes[..]);
        prop_assert_eq!(NewsReply::read(&mut r), Ok(reply));
        prop_assert_eq!(r.taken, bytes.len());
    }

    #[test]
    fn random_bytes_never_panic_a_news_reader(
        kind in prop::sample::select(news_ask::KINDS.iter().chain(news_reply::KINDS).copied().collect::<Vec<_>>()),
        junk in prop::collection::vec(any::<u8>(), 0..MAX_JUNK_BYTES),
    ) {
        let framed = frame(kind, 1, &junk);
        for bytes in [&junk[..], &framed[..]] {
            for read in [read_news_ask as Reader, read_news_reply] {
                let mut r = bytes;
                while read(&mut r).is_ok() {}
            }
        }
    }

    #[test]
    fn a_good_news_header_is_never_read_past_its_frame_or_cap(
        kind in any::<u8>(),
        len in any::<u32>(),
        tail in prop::collection::vec(any::<u8>(), 0..MAX_JUNK_BYTES),
    ) {
        check_bounded(kind, len, &tail, read_news_ask, news_ask::KINDS)?;
        check_bounded(kind, len, &tail, read_news_reply, news_reply::KINDS)?;
    }
}
