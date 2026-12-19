//! The Linux and macOS adapter against servers on the loopback: one that speaks no TLS and one whose certificate the
//! system does not trust get no byte of the request, and one its rules trust answers a GET and a POST.

mod cert;
mod server;

use super::{TlsHttp, plain};
use crate::tests::local::{HANDSHAKE, KEY, address, post, refusal};
use crate::{Field, Hop, Http, NetError, Target};
use cert::Cert;
use kx_ipc::STALL_S;
use rustls::crypto::aws_lc_rs;
use rustls::{ClientConfig, RootCertStore};
use server::{Server, TEXT};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// A client that trusts `cert` alone, as the product's trusts the system's list.
fn client_of(cert: &Cert) -> TlsHttp {
    let mut roots = RootCertStore::empty();
    roots.add(cert.der()).unwrap();
    let rules = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    TlsHttp {
        rules: OnceLock::from(Arc::new(plain(rules))),
    }
}

/// A GET of `target` from byte `from` on.
fn hop(target: &Target, from: u64) -> Hop<'_> {
    Hop {
        target,
        from,
        stall_s: *STALL_S.start(),
    }
}

#[test]
fn a_plain_http_server_behind_an_https_address_is_refused() {
    let (got, first) = refusal(|target| TlsHttp::new().send(&hop(target, 0)).err());
    assert_eq!(got, Some(NetError::Net));
    assert_eq!(first, Some(HANDSHAKE), "the request starts with TLS");
}

#[test]
fn a_post_to_a_plain_http_server_never_sends_its_key_in_clear() {
    let (got, first) = refusal(|target| TlsHttp::new().call(&post(target, &KEY)).err());
    assert_eq!(got, Some(NetError::Net));
    assert_eq!(first, Some(HANDSHAKE), "the request starts with TLS");
}

#[test]
fn a_server_the_system_does_not_trust_gets_no_request() {
    let server = Server::start(&Cert::new());
    let target = address(server.port());
    let got = TlsHttp::new().call(&post(&target, &KEY));
    assert_eq!(got.err(), Some(NetError::Net));
    assert_eq!(server.heard(), "", "nothing was sent to it");
}

#[test]
fn a_trusted_server_for_another_name_gets_no_request() {
    let cert = Cert::new();
    let server = Server::start(&cert);
    let target = Target::parse(&format!("https://localhost:{}/v1", server.port())).unwrap();
    let got = client_of(&cert).call(&post(&target, &KEY));
    assert_eq!(
        got.err(),
        Some(NetError::Net),
        "its certificate names 127.0.0.1"
    );
    assert_eq!(server.heard(), "", "nothing was sent to it");
}

#[test]
fn a_trusted_server_answers_a_resumed_download_and_a_post() {
    let cert = Cert::new();
    let client = client_of(&cert);
    let server = Server::start(&cert);
    let target = address(server.port());
    let mut reply = client.send(&hop(&target, 7)).unwrap();
    assert_eq!(read(&mut reply), TEXT);
    let heard = server.heard();
    assert!(heard.starts_with("GET /v1 HTTP/1.1\r\n"), "{heard}");
    assert!(heard.contains("\r\nRange: bytes=7-\r\n"), "{heard}");

    let server = Server::start(&cert);
    let target = address(server.port());
    let mut reply = client.call(&post(&target, &KEY)).unwrap();
    assert_eq!(
        (reply.head.status, read(&mut reply)),
        (200, TEXT.to_owned())
    );
    let heard = server.heard();
    assert!(heard.starts_with("POST /v1 HTTP/1.1\r\n"), "{heard}");
    assert!(heard.ends_with("\r\n\r\nsound"), "{heard}");
}

#[test]
fn a_handshake_that_stops_partway_is_a_stall_after_one_wait() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let target = address(listener.local_addr().unwrap().port());
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        // A handshake record of 64 bytes of which one comes, then nothing until the client leaves.
        s.write_all(&[HANDSHAKE, 3, 3, 0, 64, 2]).unwrap();
        let mut asked = Vec::new();
        let _ = s.read_to_end(&mut asked);
        asked.first().copied()
    });
    let start = Instant::now();
    let got = TlsHttp::new().call(&post(&target, &KEY));
    assert_eq!(got.err(), Some(NetError::Stall));
    let wait = Duration::from_secs((*STALL_S.start()).into());
    assert!(start.elapsed() < wait * 2, "{:?}", start.elapsed());
    assert_eq!(server.join().unwrap(), Some(HANDSHAKE));
}

#[test]
fn a_head_that_would_break_is_refused_before_it_connects() {
    let fields = [Field {
        name: "X-Key",
        value: b"a\r\nX-Evil: 1",
    }];
    let target = address(1);
    let got = TlsHttp::new().deliver(&post(&target, &fields));
    assert_eq!(got.err(), Some(NetError::Header));
}

/// The whole body of `reply` as text.
fn read(reply: &mut crate::Reply) -> String {
    let (mut out, mut buf) = (Vec::new(), [0u8; 4]);
    loop {
        match reply.body.read(&mut buf).unwrap() {
            0 => return String::from_utf8(out).unwrap(),
            n => out.extend_from_slice(&buf[..n]),
        }
    }
}
