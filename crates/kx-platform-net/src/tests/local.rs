//! A local server on the loopback that speaks plain HTTP behind an HTTPS address: what each adapter's refusal tests
//! ask, and the first byte they sent it.

use crate::{Call, Field, NetError, Target, Verb};
use kx_ipc::STALL_S;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// TLS's first byte: a handshake record.
pub const HANDSHAKE: u8 = 0x16;
/// The plain HTTP answer the server sends.
const PLAIN: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
/// The longest a server read waits, so a broken client fails the test instead of hanging it.
const READ_WAIT: Duration = Duration::from_secs(10);
/// A made-up key's header, never a real one.
pub const KEY: [Field<'static>; 1] = [Field {
    name: "Authorization",
    value: b"Bearer kx-test-key-not-real",
}];
/// A stop flag no test sets.
static NEVER: AtomicBool = AtomicBool::new(false);

/// The address of `port` on this computer.
pub fn address(port: u16) -> Target {
    Target::parse(&format!("https://{}:{port}/v1", Ipv4Addr::LOCALHOST)).unwrap()
}

/// A POST of a sound with `fields` to `target`.
pub fn post<'a>(target: &'a Target, fields: &'a [Field<'a>]) -> Call<'a> {
    Call {
        target,
        verb: Verb::Post,
        fields,
        body: b"sound",
        keep: &[],
        stall_s: *STALL_S.start(),
        stop: &NEVER,
    }
}

/// What `ask` gives for the plain server's address, and the first byte the server got.
pub fn refusal(ask: impl FnOnce(&Target) -> Option<NetError>) -> (Option<NetError>, Option<u8>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let done = Arc::new(AtomicBool::new(false));
    let server = {
        let done = Arc::clone(&done);
        std::thread::spawn(move || serve(&listener, &done))
    };
    let got = ask(&address(port));
    done.store(true, Ordering::SeqCst);
    drop(TcpStream::connect((Ipv4Addr::LOCALHOST, port)));
    (got, server.join().unwrap())
}

/// Answers each connection with `PLAIN` until `done`; gives the first byte the first client sent.
fn serve(listener: &TcpListener, done: &AtomicBool) -> Option<u8> {
    let mut first = None;
    for stream in listener.incoming() {
        if done.load(Ordering::SeqCst) {
            break;
        }
        let Ok(mut s) = stream else { continue };
        let _ = s.set_read_timeout(Some(READ_WAIT));
        let mut byte = [0u8; 1];
        if s.read(&mut byte).is_ok_and(|n| n == 1) {
            first.get_or_insert(byte[0]);
        }
        let _ = s.write_all(PLAIN);
    }
    first
}
