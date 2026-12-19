//! Reaching a server: a local one answers, each wait is the caller's, and a closed port and a name no computer can have
//! fail as the connection.

use super::{drain, get, target};
use crate::NetError;
use crate::wire::{dial, exchange, share};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

/// Long enough for a loopback connection on a busy machine.
const WAIT: Duration = Duration::from_secs(10);

/// A local server's listener and port.
fn local() -> (TcpListener, u16) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

#[test]
fn a_local_server_answers_over_a_dialled_stream() {
    let (listener, port) = local();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let (mut asked, mut byte) = (Vec::new(), [0u8; 1]);
        while !asked.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut byte).unwrap();
            asked.extend(byte);
        }
        s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
            .unwrap();
    });
    let stream = dial(&Ipv4Addr::LOCALHOST.to_string(), port, WAIT).unwrap();
    assert_eq!(stream.read_timeout().unwrap(), Some(WAIT));
    assert_eq!(stream.write_timeout().unwrap(), Some(WAIT));
    let mut reply = exchange(stream, &get(&target(), &[])).unwrap();
    assert_eq!(drain(&mut reply), Ok(b"ok".to_vec()));
    server.join().unwrap();
}

#[test]
fn the_time_left_is_shared_by_the_addresses_left() {
    assert_eq!(share(WAIT, 4), WAIT / 4);
    assert_eq!(
        share(WAIT, 1),
        WAIT,
        "a quick refusal leaves its time to the next"
    );
    assert!(
        share(Duration::ZERO, 2) > Duration::ZERO,
        "no wait is refused as a wait of none"
    );
}

#[test]
fn a_closed_port_and_an_impossible_name_fail_as_the_connection() {
    let (listener, port) = local();
    drop(listener);
    let closed = dial(&Ipv4Addr::LOCALHOST.to_string(), port, WAIT);
    assert_eq!(closed.err(), Some(NetError::Net));
    // A label holds 63 letters at most, so the system refuses this name without asking the network.
    let name = format!("{}.invalid", "a".repeat(64));
    assert_eq!(dial(&name, port, WAIT).err(), Some(NetError::Net));
}
