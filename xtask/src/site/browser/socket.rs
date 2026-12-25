//! The little of WebSocket (RFC 6455) a browser's own debugging port needs: whole text messages, on this computer only.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::time::Duration;

use super::super::base64;

/// What the browser answers when it takes the connection, and what ends its answer.
const TAKEN: &str = " 101 ";
const BLANK: &str = "\r\n";
/// A frame's first byte: its last-of-the-message bit and its kind.
const LAST: u8 = 0x80;
const KIND: u8 = 0x0f;
const TEXT: u8 = 0x1;
const CLOSE: u8 = 0x8;
/// A frame's second byte: its mask bit and its length, or which longer length follows.
const MASKED: u8 = 0x80;
const LENGTH: u8 = 0x7f;
const TWO: u8 = 126;
const EIGHT: u8 = 127;
/// A client must mask what it sends. The mask guards proxies on the way, and here there is none, so any will do.
const MASK: [u8; 4] = [0x4b, 0x65, 0x79, 0x58];
/// The bytes of the key that opens the connection.
const KEY: [u8; 16] = *b"KeyXtend's book!";

/// A connection that carries text messages.
pub(super) struct Socket<S> {
    stream: BufReader<S>,
}

/// Connects to `path` on this computer's `port`; every read gives up after `wait`.
pub(super) fn connect(port: u16, path: &str, wait: Duration) -> io::Result<Socket<TcpStream>> {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
    stream.set_read_timeout(Some(wait))?;
    stream.set_nodelay(true)?;
    Socket::open(stream, port, path)
}

impl<S: Read + Write> Socket<S> {
    /// Asks the other end of `stream` to speak WebSocket.
    fn open(mut stream: S, port: u16, path: &str) -> io::Result<Self> {
        let key = base64::encode(&KEY);
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )?;
        let mut stream = BufReader::new(stream);
        let mut line = String::new();
        stream.read_line(&mut line)?;
        if !line.contains(TAKEN) {
            return Err(io::Error::other(format!(
                "the browser answered {}",
                line.trim()
            )));
        }
        while line != BLANK {
            line.clear();
            if stream.read_line(&mut line)? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(Self { stream })
    }

    /// Sends one message.
    pub(super) fn send(&mut self, text: &str) -> io::Result<()> {
        let bytes = text.as_bytes();
        let mut frame = vec![LAST | TEXT];
        match (u8::try_from(bytes.len()), u16::try_from(bytes.len())) {
            (Ok(n), _) if n < TWO => frame.push(MASKED | n),
            (_, Ok(n)) => {
                frame.push(MASKED | TWO);
                frame.extend(n.to_be_bytes());
            }
            _ => {
                frame.push(MASKED | EIGHT);
                frame.extend((bytes.len() as u64).to_be_bytes());
            }
        }
        frame.extend(MASK);
        frame.extend(bytes.iter().zip(MASK.iter().cycle()).map(|(b, m)| b ^ m));
        self.stream.get_mut().write_all(&frame)
    }

    /// The next message, whole.
    pub(super) fn next(&mut self) -> io::Result<String> {
        let mut message = Vec::new();
        loop {
            let [first, second] = self.take()?;
            let length = match second & LENGTH {
                TWO => u64::from(u16::from_be_bytes(self.take()?)),
                EIGHT => u64::from_be_bytes(self.take()?),
                short => u64::from(short),
            };
            let kind = first & KIND;
            if kind == CLOSE {
                return Err(io::ErrorKind::ConnectionAborted.into());
            }
            let mut body = Vec::new();
            let read = (&mut self.stream).take(length).read_to_end(&mut body)?;
            if u64::try_from(read).ok() != Some(length) {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            // Kinds above a close only ask whether this end still lives, and the browser does not mind silence.
            if kind > CLOSE {
                continue;
            }
            message.extend(body);
            if first & LAST != 0 {
                return String::from_utf8(message).map_err(io::Error::other);
            }
        }
    }

    /// The next `N` bytes.
    fn take<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut bytes = [0; N];
        self.stream.read_exact(&mut bytes)?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests;
