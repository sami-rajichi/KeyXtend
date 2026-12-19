//! The request's own bytes: its head in one block sized once, the host with any port but HTTPS's own, the body after
//! it, and nothing more once the call is stopped.

use super::{NEVER, Script, get, script};
use crate::wire::{ask, exchange};
use crate::{Call, Field, NetError, Target, Verb};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// An answer with no body.
const EMPTY: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
/// A made-up key, never a real one.
const KEY: &[u8] = b"Bearer kx-test-key-not-real";

/// A POST of `body` to `target` with a key, ended by `stop`.
fn post<'a>(
    target: &'a Target,
    fields: &'a [Field<'a>],
    body: &'a [u8],
    stop: &'a AtomicBool,
) -> Call<'a> {
    Call {
        verb: Verb::Post,
        fields,
        body,
        stop,
        ..get(target, &[])
    }
}

/// What `call` sends over a server that answers `EMPTY`.
fn sent(call: &Call<'_>) -> (Result<u16, NetError>, Vec<u8>) {
    let stream: Script = script(EMPTY, EMPTY.len());
    let kept = Arc::clone(&stream.sent);
    let got = exchange(stream, call).map(|r| r.head.status);
    let bytes = kept.lock().unwrap().clone();
    (got, bytes)
}

#[test]
fn a_get_names_its_path_host_and_agent_and_closes() {
    let target = Target::parse("https://models.example/a/m.bin?v=2").unwrap();
    let (got, bytes) = sent(&get(&target, &[]));
    assert_eq!(got, Ok(200));
    let want = "GET /a/m.bin?v=2 HTTP/1.1\r\nHost: models.example\r\nUser-Agent: KeyXtend\r\nConnection: close\r\n\r\n";
    assert_eq!(String::from_utf8(bytes).unwrap(), want);
}

#[test]
fn a_post_names_its_port_fields_and_length_then_sends_its_body() {
    let target = Target::parse("https://api.example:8443/v1").unwrap();
    let fields = [Field {
        name: "Authorization",
        value: KEY,
    }];
    let (got, bytes) = sent(&post(&target, &fields, b"sound", &NEVER));
    assert_eq!(got, Ok(200));
    let want = "POST /v1 HTTP/1.1\r\nHost: api.example:8443\r\nUser-Agent: KeyXtend\r\nConnection: close\r\n\
                Content-Length: 5\r\nAuthorization: Bearer kx-test-key-not-real\r\n\r\nsound";
    assert_eq!(String::from_utf8(bytes).unwrap(), want);
}

#[test]
fn the_head_takes_its_room_once() {
    let target = Target::parse("https://api.example/v1").unwrap();
    let fields = [Field {
        name: "Authorization",
        value: KEY,
    }];
    let head = ask::head(&post(&target, &fields, b"", &NEVER)).unwrap();
    assert!(head.ends_with(b"kx-test-key-not-real\r\n\r\n"));
    assert_eq!(
        head.capacity(),
        head.len(),
        "no growth left a copy of the key"
    );
}

#[test]
fn a_stopped_call_sends_nothing() {
    let target = Target::parse("https://api.example/v1").unwrap();
    let (got, bytes) = sent(&post(&target, &[], b"sound", &AtomicBool::new(true)));
    assert_eq!((got, bytes), (Err(NetError::Stopped), Vec::new()));
}
