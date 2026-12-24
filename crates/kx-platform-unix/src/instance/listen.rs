//! The running copy's socket: a thread accepts each later copy, hears only this user's, reads one word within the
//! table's wait, hands its command to the listener and keeps the stream open for the answer. A stop flag and the wake
//! pair end the thread on every system, and no socket option is set, as macOS refuses one once the sender went.

use super::handed::Open;
use super::ids::{self, Uid};
use super::peer::{sender, timespec};
use super::{Slot, Table, decode, heard, limit};
use kx_platform::ui::{Asked, Command};
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;
use rustix::net::{RecvFlags, recv};
use std::fs::{self, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Instant;

/// The socket thread's name.
const THREAD: &str = "kx-instance";

/// The running copy's socket file and the thread that hears it.
pub(super) struct Listener {
    path: PathBuf,
    stop: Arc<AtomicBool>,
    /// This end of the wake pair; dropping it wakes the thread, which then sees the stop.
    wake: Option<UnixStream>,
    thread: Option<JoinHandle<()>>,
    /// The later copies that wait for an answer.
    open: Open,
}

impl Listener {
    /// Binds the socket at `path`, the user's alone, in place of a crashed copy's, and starts its thread.
    pub(super) fn start(path: &Path, table: &'static Table, slot: Slot) -> io::Result<Self> {
        match fs::remove_file(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        let socket = UnixListener::bind(path)?;
        fs::set_permissions(path, Permissions::from_mode(table.file_mode))?;
        // Never blocking, so a copy gone between the wait and its accept cannot hold the thread past the wake.
        socket.set_nonblocking(true)?;
        let (wake, woken) = UnixStream::pair()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let open = Open::default();
        let waiting = open.clone();
        let thread = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || serve(&socket, &woken, table, &slot, &waiting, &stopped))?;
        Ok(Self {
            path: path.to_owned(),
            stop,
            wake: Some(wake),
            thread: Some(thread),
            open,
        })
    }

    /// Stops hearing: wakes the thread to end, waits for it unless on its own thread, and removes the socket file.
    pub(super) fn stop(mut self) {
        self.halt();
    }

    /// The stop's steps, once.
    fn halt(&mut self) {
        let Some(thread) = self.thread.take() else {
            return;
        };
        self.stop.store(true, Ordering::SeqCst);
        drop(self.wake.take());
        if thread.thread().id() != thread::current().id() {
            let _ = thread.join();
        }
        self.open.close();
        let _ = fs::remove_file(&self.path);
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.halt();
    }
}

/// Accepts each later copy until the stop, handing its command to the listener in `slot`, its stream kept in `open`.
fn serve(
    socket: &UnixListener,
    woken: &UnixStream,
    table: &Table,
    slot: &Slot,
    open: &Open,
    stop: &AtomicBool,
) {
    loop {
        // The flag decides, as macOS may tell only the copy when both the copy and the wake are waiting.
        let woke = woke(socket, woken);
        if stop.load(Ordering::SeqCst) || matches!(woke, Ok(true)) {
            return;
        }
        match woke.and_then(|_| socket.accept()) {
            Ok((stream, _)) => {
                if let Some(command) = take(&stream, table, ids::user()) {
                    let answer = open.keep(stream);
                    heard(slot, Asked { command, answer });
                }
            }
            Err(e) if passing(&e) => {}
            Err(e) => {
                tracing::warn!(error = %e, "the command socket stopped, so later copies cannot reach this one");
                return;
            }
        }
    }
}

/// Waits for a later copy or the wake: true once woken.
fn woke(socket: &UnixListener, woken: &UnixStream) -> io::Result<bool> {
    let mut fds = [
        PollFd::new(socket, PollFlags::IN),
        PollFd::new(woken, PollFlags::IN),
    ];
    poll(&mut fds, None)?;
    let [_, wake] = &fds;
    Ok(!wake.revents().is_empty())
}

/// True for an error that ends only this try: a signal, or a copy gone before its accept.
fn passing(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        ErrorKind::Interrupted | ErrorKind::ConnectionAborted | ErrorKind::WouldBlock
    )
}

/// The command a later copy sent on `stream`: only from user `me`, one word within the table's wait.
fn take(stream: &UnixStream, table: &Table, me: Uid) -> Option<Command> {
    if sender(stream)? != me {
        tracing::warn!("a command from another user was refused");
        return None;
    }
    let mut bytes = vec![0; limit()];
    let by = Instant::now().checked_add(table.read())?;
    let got = word(stream, &mut bytes, by)?;
    decode(bytes.get(..got)?)
}

/// Fills `bytes` from `stream` until the sender's end, a full buffer or `by`, so a slow sender costs the wait once;
/// how many came, or `None` when the socket failed.
fn word(stream: &UnixStream, bytes: &mut [u8], by: Instant) -> Option<usize> {
    let mut got = 0;
    while let Some(room) = bytes.get_mut(got..).filter(|room| !room.is_empty()) {
        let left = by.saturating_duration_since(Instant::now());
        let mut fds = [PollFd::new(stream, PollFlags::IN)];
        match poll(&mut fds, Some(&timespec(left))) {
            Ok(0) => break,
            Ok(_) | Err(Errno::INTR) => {}
            Err(_) => return None,
        }
        match recv(stream, room, RecvFlags::DONTWAIT) {
            Ok((0, _)) => break,
            Ok((n, _)) => got += n,
            // A socket told ready that gives nothing still ends at the wait.
            Err(Errno::AGAIN | Errno::INTR) if Instant::now() < by => {}
            Err(Errno::AGAIN | Errno::INTR) => break,
            Err(_) => return None,
        }
    }
    Some(got)
}

#[cfg(test)]
mod tests;
