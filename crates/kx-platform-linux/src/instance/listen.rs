//! The running copy's socket: a thread accepts each later copy, hears only this user's (`SO_PEERCRED`), reads one word
//! within the table's wait and hands its command to the listener. Shutting the socket down wakes the thread to end.

use super::ids::{self, Uid};
use super::{Slot, Table, decode, heard, limit};
use kx_platform::ui::Command;
use rustix::net::{RecvFlags, Shutdown, recv, shutdown, sockopt::socket_peercred};
use std::fs::{self, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

/// The socket thread's name.
const THREAD: &str = "kx-instance";

/// The running copy's socket and the thread that hears it.
pub(super) struct Listener {
    socket: UnixListener,
    path: PathBuf,
    stop: Arc<AtomicBool>,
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
        let served = socket.try_clone()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        let me = ids::user();
        let thread = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || serve(&served, table, &slot, me, &stopped))?;
        Ok(Self {
            socket,
            path: path.to_owned(),
            stop,
            thread: Some(thread),
        })
    }

    /// Stops hearing: shuts the socket down, waits for a running listener unless on its own thread, and removes the
    /// socket file.
    pub(super) fn stop(mut self) {
        self.halt();
    }

    /// The stop's steps, once.
    fn halt(&mut self) {
        let Some(thread) = self.thread.take() else {
            return;
        };
        self.stop.store(true, Ordering::SeqCst);
        if let Err(e) = shutdown(&self.socket, Shutdown::Both) {
            tracing::warn!(error = %e, "the command socket did not shut down");
        }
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

/// Accepts each later copy until the stop, handing its command to the listener in `slot`.
fn serve(socket: &UnixListener, table: &Table, slot: &Slot, me: Uid, stop: &AtomicBool) {
    loop {
        let accepted = socket.accept();
        if stop.load(Ordering::SeqCst) {
            return;
        }
        match accepted {
            Ok((stream, _)) => {
                if let Some(command) = take(&stream, table, me) {
                    heard(slot, command);
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::Interrupted | ErrorKind::ConnectionAborted
                ) => {}
            Err(e) => {
                tracing::warn!(error = %e, "the command socket stopped, so later copies cannot reach this one");
                return;
            }
        }
    }
}

/// The command a later copy sent on `stream`: only from user `me`, one word within the table's wait.
fn take(stream: &UnixStream, table: &Table, me: Uid) -> Option<Command> {
    let peer = socket_peercred(stream).ok()?;
    if peer.uid != me {
        tracing::warn!("a command from another user was refused");
        return None;
    }
    stream.set_read_timeout(Some(table.read())).ok()?;
    let mut bytes = vec![0; limit()];
    // One read: with `WAITALL` the kernel spends the wait across the whole read, so a slow sender costs it only once.
    let (got, _) = recv(stream, &mut bytes[..], RecvFlags::WAITALL).ok()?;
    decode(bytes.get(..got)?)
}
