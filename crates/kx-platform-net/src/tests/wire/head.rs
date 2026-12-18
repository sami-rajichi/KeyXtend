//! An answer's head: the status and headers the rules read, however its bytes arrive, an interim answer skipped, and
//! every head that cannot be trusted refused.

use super::{Script, answer, get, script, target};
use crate::NetError;
use crate::wire::{HEAD_BYTES, exchange, reply};
use std::io::ErrorKind;
use std::time::{Duration, Instant};

/// A redirect with the headers the rules read and one a call keeps.
const MOVED: &[u8] =
    b"HTTP/1.1 302 Found\r\nlocation: https://cdn.example/x\r\nContent-Range: bytes 4-9/10\r\n\
                       Retry-After:  7 \r\nContent-Length: 6\r\n\r\nabcdef";

/// The fault an answer of `text` gives.
fn refused(text: &[u8]) -> Option<NetError> {
    answer(text, text.len().max(1), &["X-Kept"]).err()
}

#[test]
fn a_head_reads_the_same_whole_or_a_byte_at_a_time() {
    for step in [1, 7, MOVED.len()] {
        let reply = answer(MOVED, step, &["retry-after", "X-None"]).unwrap();
        let head = &reply.head;
        assert_eq!(head.status, 302, "{step}");
        assert_eq!(head.location.as_deref(), Some("https://cdn.example/x"));
        assert_eq!(head.range.as_deref(), Some("bytes 4-9/10"));
        assert_eq!(head.length.as_deref(), Some("6"));
        assert_eq!(head.extra, [("retry-after".to_owned(), "7".to_owned())]);
    }
}

#[test]
fn an_interim_answer_is_skipped() {
    let text =
        b"HTTP/1.1 103 Early Hints\r\nLink: </a>\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
    for step in [5, text.len()] {
        assert_eq!(answer(text, step, &[]).unwrap().head.status, 200);
    }
}

#[test]
fn an_answer_that_is_not_http_is_refused() {
    for text in [
        &b"SSH-2.0-x\r\n\r\n"[..],
        b"HTTP/1.1 2x0 OK\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nBad Name: v\r\n\r\n",
    ] {
        assert_eq!(refused(text), Some(NetError::Server));
    }
}

#[test]
fn lengths_that_differ_or_an_unknown_coding_are_refused() {
    let two = |a: &str, b: &str| format!("HTTP/1.1 200 OK\r\n{a}\r\n{b}\r\n\r\n").into_bytes();
    for text in [
        two("Content-Length: 5", "Content-Length: 6"),
        two("Content-Length: 5", "Content-Length: +5"),
        two("Transfer-Encoding: gzip", "A: b"),
        two("Transfer-Encoding: gzip, chunked", "A: b"),
        two("Transfer-Encoding: chunked", "Transfer-Encoding: chunked"),
    ] {
        assert_eq!(refused(&text), Some(NetError::Server));
    }
    let same = two("Content-Length: 0", "Content-Length: 0");
    assert_eq!(refused(&same), None);
}

#[test]
fn a_header_too_long_or_not_text_is_refused_only_when_it_is_read() {
    let long = "a".repeat(kx_ipc::MAX_URL_BYTES + 1);
    let with = |name: &str, value: &[u8]| {
        let mut text = format!("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n{name}: ").into_bytes();
        text.extend_from_slice(value);
        text.extend_from_slice(b"\r\n\r\n");
        text
    };
    assert_eq!(refused(&with("X-Other", long.as_bytes())), None);
    assert_eq!(
        refused(&with("X-Kept", long.as_bytes())),
        Some(NetError::Server)
    );
    assert_eq!(refused(&with("X-Other", b"\xff\xfe")), None);
    assert_eq!(
        refused(&with("X-Kept", b"\xff\xfe")),
        Some(NetError::Server)
    );
}

#[test]
fn a_head_without_end_is_refused_at_its_cap() {
    let mut text = b"HTTP/1.1 200 OK\r\nA: ".to_vec();
    text.resize(HEAD_BYTES + 1, b'a');
    assert_eq!(refused(&text), Some(NetError::Server));
    let many = format!("HTTP/1.1 200 OK\r\n{}\r\n", "A: b\r\n".repeat(400));
    assert_eq!(
        refused(many.as_bytes()),
        Some(NetError::Server),
        "too many headers"
    );
    let hints = "HTTP/1.1 103 Early Hints\r\n\r\n".repeat(HEAD_BYTES / 20);
    assert_eq!(
        refused(hints.as_bytes()),
        Some(NetError::Server),
        "interim answers without end"
    );
}

#[test]
fn a_head_that_drips_past_its_wait_is_a_stall_however_it_drips() {
    let drip = || script(MOVED, 1);
    let late = reply(drip(), &[], Instant::now());
    assert_eq!(late.err(), Some(NetError::Stall));
    let in_time = reply(drip(), &[], Instant::now() + Duration::from_secs(60));
    assert_eq!(in_time.map(|r| r.head.status), Ok(302));
}

#[test]
fn a_server_that_goes_or_stays_quiet_before_its_answer_is_told_apart() {
    assert_eq!(refused(b""), Some(NetError::Net));
    assert_eq!(refused(b"HTTP/1.1 200"), Some(NetError::Net));
    for (kind, want) in [
        (ErrorKind::WouldBlock, NetError::Stall),
        (ErrorKind::TimedOut, NetError::Stall),
        (ErrorKind::ConnectionReset, NetError::Net),
        (ErrorKind::UnexpectedEof, NetError::Net),
    ] {
        let reads = [Ok(b"HTTP/1.1 200 OK\r\n".to_vec()), Err(kind)].into();
        let stream = Script {
            reads,
            ..Script::default()
        };
        assert_eq!(exchange(stream, &get(&target(), &[])).err(), Some(want));
    }
}
