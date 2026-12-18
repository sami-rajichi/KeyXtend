//! The running copy's socket: a thread accepts each later copy, hears only this user's, reads one word
//! within the table's wait and hands its command to the listener. Closing the wake pair ends the thread on every system.

use super::ids::{self, Uid};
use super::peer::sender;
use super::{Slot, Table, decode, heard, limit};
use kx_platform::ui::Command;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::net::{RecvFlags, recv};
use std::fs::{self, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

/// The socket thread's name.
const THREAD: &str = "kx-instance";

/// The running copy's socket file and the thread that hears it.
pub(super) struct Listener {
    path: PathBuf,
    /// This end of the wake pair; dropping it wakes the thread to end.
    wake: Option<UnixStream>,
    thread: Option<JoinHandle<()>>,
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
        let me = ids::user();
        let thread = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || serve(&socket, &woken, table, &slot, me))?;
        Ok(Self {
            path: path.to_owned(),
            wake: Some(wake),
            thread: Some(thread),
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
        drop(self.wake.take());
        if thread.thread().id() != thread::current().id() {
            let _ = thread.join();
        }
        let _ = fs::remove_file(&self.path);
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.halt();
    }
}

/// Accepts each later copy until woken, handing its command to the listener in `slot`.
fn serve(socket: &UnixListener, woken: &UnixStream, table: &Table, slot: &Slot, me: Uid) {
    loop {
        let accepted = match waiting(socket, woken) {
            Ok(true) => socket.accept(),
            Ok(false) => return,
            Err(e) => Err(e),
        };
        match accepted {
            Ok((stream, _)) => {
                if let Some(command) = take(&stream, table, me) {
                    heard(slot, command);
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

/// Waits for a later copy or the wake: true for a copy, false once woken, the wake winning when both come.
fn waiting(socket: &UnixListener, woken: &UnixStream) -> io::Result<bool> {
    let mut fds = [
        PollFd::new(socket, PollFlags::IN),
        PollFd::new(woken, PollFlags::IN),
    ];
    poll(&mut fds, None)?;
    let [_, wake] = &fds;
    Ok(wake.revents().is_empty())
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
    // macOS gives an accepted socket the listener's non-blocking mode, so the timed read needs it blocking.
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(table.read())).ok()?;
    let mut bytes = vec![0; limit()];
    // One read: with `WAITALL` the kernel spends the wait across the whole read, so a slow sender costs it only once.
    let (got, _) = recv(stream, &mut bytes[..], RecvFlags::WAITALL).ok()?;
    decode(bytes.get(..got)?)
}

#[cfg(test)]
mod tests;
