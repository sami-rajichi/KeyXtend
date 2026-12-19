//! Reaching a server: its name looked up on a thread of its own, as the system's lookup takes no wait, then its
//! addresses tried in the system's order.

use super::fault;
use crate::NetError;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

/// The lookup thread's name.
const THREAD: &str = "kx-lookup";
/// The shortest wait for an address, as the system refuses a wait of none.
const LEAST: Duration = Duration::from_millis(1);

/// A connection to `host` at `port` whose every later read and write waits at most `wait`, as the lookup and the
/// connection did; its addresses share that.
///
/// # Errors
/// `Stall` when a wait ran out, `Net` when no address answers, `Internal` when the system refuses a thread or a wait.
pub(crate) fn dial(host: &str, port: u16, wait: Duration) -> Result<TcpStream, NetError> {
    let found = look_up(host, port, wait)?;
    let until = Instant::now() + wait;
    let mut why = NetError::Net;
    for (at, address) in found.iter().enumerate() {
        let left = until.saturating_duration_since(Instant::now());
        match TcpStream::connect_timeout(address, share(left, found.len() - at)) {
            Ok(stream) => return held(stream, wait),
            // A stall on any address says more than a quick refusal on another.
            Err(e) if fault(&e) == NetError::Stall => why = NetError::Stall,
            Err(_) => {}
        }
    }
    Err(why)
}

/// An address's part of the time `left` with `addresses` to try, itself among them.
pub(crate) fn share(left: Duration, addresses: usize) -> Duration {
    (left / u32::try_from(addresses).unwrap_or(u32::MAX).max(1)).max(LEAST)
}

/// `stream` with `wait` on each read and write, its small writes sent at once.
fn held(stream: TcpStream, wait: Duration) -> Result<TcpStream, NetError> {
    let set = stream
        .set_read_timeout(Some(wait))
        .and_then(|()| stream.set_write_timeout(Some(wait)))
        .and_then(|()| stream.set_nodelay(true));
    set.map(|()| stream).map_err(|_| NetError::Internal)
}

/// `host`'s addresses at `port`, in the order the system prefers them; a lookup past `wait` ends on its own thread.
fn look_up(host: &str, port: u16, wait: Duration) -> Result<Vec<SocketAddr>, NetError> {
    let (tell, told) = sync_channel(1);
    let host = host.to_owned();
    let ask = move || {
        let found = (host.as_str(), port).to_socket_addrs();
        let _ = tell.send(found.map(Iterator::collect::<Vec<_>>));
    };
    thread::Builder::new()
        .name(THREAD.to_owned())
        .spawn(ask)
        .map_err(|_| NetError::Internal)?;
    match told.recv_timeout(wait) {
        Ok(Ok(found)) if !found.is_empty() => Ok(found),
        Ok(_) => Err(NetError::Net),
        Err(RecvTimeoutError::Timeout) => Err(NetError::Stall),
        Err(RecvTimeoutError::Disconnected) => Err(NetError::Internal),
    }
}
