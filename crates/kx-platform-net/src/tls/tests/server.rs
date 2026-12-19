//! A server on the loopback that speaks TLS with a test certificate, hears one request and answers it.

use super::cert::Cert;
use rustls::crypto::aws_lc_rs;
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// What it answers, in two chunks.
pub const TEXT: &str = "a model";
/// The answer's bytes.
const ANSWER: &[u8] =
    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\na m\r\n4\r\nodel\r\n0\r\n\r\n";
/// The end of a request's head.
const END: &str = "\r\n\r\n";
/// The header that tells a body's length.
const LENGTH: &str = "Content-Length: ";
/// The longest a read waits, so a broken client fails the test instead of hanging it.
const WAIT: Duration = Duration::from_secs(10);

/// The server, on a thread of its own until it answered.
pub struct Server {
    port: u16,
    thread: JoinHandle<String>,
}

impl Server {
    /// Starts one that proves itself with `cert`.
    pub fn start(cert: &Cert) -> Self {
        let rules = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.der()], cert.key())
            .unwrap();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let rules = Arc::new(rules);
        let thread = std::thread::spawn(move || {
            let (tcp, _) = listener.accept().unwrap();
            hear(tcp, rules)
        });
        Self { port, thread }
    }

    /// Where it listens.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The request it got, or nothing when the client left before sending one.
    pub fn heard(self) -> String {
        self.thread.join().unwrap()
    }
}

/// Reads one whole request over `tcp` and answers it; gives what was read before the client left.
fn hear(tcp: TcpStream, rules: Arc<ServerConfig>) -> String {
    tcp.set_read_timeout(Some(WAIT)).unwrap();
    let mut stream = StreamOwned::new(ServerConnection::new(rules).unwrap(), tcp);
    let (mut got, mut buf) = (Vec::new(), [0u8; 256]);
    while !whole(&String::from_utf8_lossy(&got)) {
        match stream.read(&mut buf) {
            Ok(n) if n > 0 => got.extend_from_slice(&buf[..n]),
            _ => return String::from_utf8(got).unwrap(),
        }
    }
    stream.write_all(ANSWER).unwrap();
    stream.conn.send_close_notify();
    let _ = stream.flush();
    String::from_utf8(got).unwrap()
}

/// Whether `text` holds a whole request: its head, and the body its length tells.
fn whole(text: &str) -> bool {
    let Some((head, body)) = text.split_once(END) else {
        return false;
    };
    let told = head.lines().find_map(|l| l.strip_prefix(LENGTH));
    body.len() >= told.map_or(0, |n| n.parse().unwrap())
}
