//! An answer's body: ended by its length, its last chunk or the connection's close, and cut short told as a fault.

use super::{Script, answer, drain, get, target};
use crate::NetError;
use crate::wire::{LINE_BYTES, exchange};
use std::io::ErrorKind;

/// The body of `head` and `body`, read `step` bytes at a time.
fn body(head: &str, body: &[u8], step: usize) -> Result<Vec<u8>, NetError> {
    let mut text = format!("HTTP/1.1 200 OK\r\n{head}\r\n").into_bytes();
    text.extend_from_slice(body);
    drain(&mut answer(&text, step, &[])?)
}

#[test]
fn a_length_ends_the_body_there_and_nothing_after_it_is_read() {
    for step in [1, 3, 500] {
        let got = body("Content-Length: 6\r\n", b"abcdefEXTRA", step);
        assert_eq!(got, Ok(b"abcdef".to_vec()), "{step}");
    }
}

#[test]
fn a_body_shorter_than_its_length_is_a_broken_connection() {
    let got = body("Content-Length: 6\r\n", b"abc", 2);
    assert_eq!(got, Err(NetError::Net));
}

#[test]
fn chunks_join_and_the_last_one_ends_the_body() {
    let chunks = b"3\r\nabc\r\nA;note=x\r\n0123456789\r\n0\r\nTrailer: t\r\n\r\n";
    for step in [1, 4, 500] {
        let got = body("Transfer-Encoding: Chunked\r\n", chunks, step);
        assert_eq!(got, Ok(b"abc0123456789".to_vec()), "{step}");
    }
}

#[test]
fn a_chunked_answer_tells_no_length() {
    let text =
        b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
    let mut reply = answer(text, 500, &[]).unwrap();
    assert_eq!(reply.head.length, None, "the chunks say where it ends");
    assert_eq!(drain(&mut reply), Ok(Vec::new()));
}

#[test]
fn a_broken_chunk_is_refused() {
    let long = "a".repeat(LINE_BYTES + 1);
    for (chunks, want) in [
        ("zz\r\nabc\r\n", NetError::Server),
        // A line without a size is no last chunk, or a cut answer would pass as whole.
        ("\r\n\r\n", NetError::Server),
        (";x\r\n\r\n", NetError::Server),
        (" 0\r\n\r\n", NetError::Server),
        ("3\r\nabcXX", NetError::Server),
        (long.as_str(), NetError::Server),
        ("3;", NetError::Net),
        ("3\r\nab", NetError::Net),
        ("3\r\nabc\r\n", NetError::Net),
    ] {
        let got = body("Transfer-Encoding: chunked\r\n", chunks.as_bytes(), 500);
        assert_eq!(got, Err(want), "{}", &chunks[..chunks.len().min(9)]);
    }
}

#[test]
fn without_a_length_the_body_runs_to_the_close() {
    assert_eq!(body("", b"abcdef", 4), Ok(b"abcdef".to_vec()));
}

#[test]
fn a_close_without_tls_goodbye_is_a_cut_body_not_its_end() {
    let reads = [
        Ok(b"HTTP/1.1 200 OK\r\n\r\nabc".to_vec()),
        Err(ErrorKind::UnexpectedEof),
    ];
    let stream = Script {
        reads: reads.into(),
        ..Script::default()
    };
    let mut reply = exchange(stream, &get(&target(), &[])).unwrap();
    assert_eq!(drain(&mut reply), Err(NetError::Net));
}

#[test]
fn an_answer_that_has_no_body_ends_at_once() {
    for status in ["204 No Content", "304 Not Modified"] {
        let text = format!("HTTP/1.1 {status}\r\n\r\nEXTRA");
        let mut reply = answer(text.as_bytes(), 500, &[]).unwrap();
        assert_eq!(drain(&mut reply), Ok(Vec::new()), "{status}");
    }
}

#[test]
fn an_empty_buffer_reads_nothing_and_ends_nothing() {
    let text = b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nabc";
    let mut reply = answer(text, 500, &[]).unwrap();
    assert_eq!(reply.body.read(&mut []), Ok(0));
    assert_eq!(drain(&mut reply), Ok(b"abc".to_vec()));
}
