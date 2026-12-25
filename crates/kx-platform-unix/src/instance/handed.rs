//! A command handed over the socket and its answer: the running copy writes one byte once it heard the command and one
//! once it took it, and closes the stream as it stops hearing. An older version closes it with no byte at all.

use super::end::end_named;
use super::{Table, lock};
use kx_platform::ui::{Answer, Handed, Reply, UiError};
use rustix::io::Errno;
use rustix::net::{RecvFlags, recv};
use std::collections::BTreeMap;
use std::io::Write;
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Written once the running copy heard the command.
const HEARD: u8 = 1;
/// Written once the part that carries it out took it.
const TAKEN: u8 = 2;

/// The later copies whose streams stay open for an answer, by number.
#[derive(Clone, Default)]
pub(super) struct Open(Arc<Mutex<Streams>>);

#[derive(Default)]
struct Streams {
    /// How many came, which numbers the next one.
    came: u64,
    waiting: BTreeMap<u64, UnixStream>,
}

impl Open {
    /// Tells the later copy on `stream` that its command was heard and keeps the stream; gives the answer it waits for.
    pub(super) fn keep(&self, mut stream: UnixStream) -> Answer {
        // One byte never blocks, and a copy that went meanwhile waits for nothing.
        let _ = stream.write_all(&[HEARD]);
        let mut streams = lock(&self.0);
        streams.came += 1;
        let at = streams.came;
        streams.waiting.insert(at, stream);
        let open = self.clone();
        Answer::new(move || {
            let stream = lock(&open.0).waiting.remove(&at);
            let _ = stream.map(|mut s| s.write_all(&[TAKEN]));
        })
    }

    /// Closes every stream, which tells each later copy that this one stopped hearing.
    pub(super) fn close(&self) {
        for stream in std::mem::take(&mut lock(&self.0).waiting).into_values() {
            // By name, as a worker that is just starting holds our open files for a moment. Our half alone: the later
            // copy shut its own, after which macOS refuses to shut both and leaves ours open.
            let _ = stream.shutdown(Shutdown::Write);
        }
    }
}

/// A command on its way over `stream` to the running copy.
pub(super) struct UnixHanded {
    stream: UnixStream,
    dir: OwnedFd,
    table: &'static Table,
    /// The process the lock file named; none for an older version, which is never ended.
    pid: Option<u32>,
    /// The last byte that came.
    last: Option<u8>,
}

impl UnixHanded {
    /// The command sent on `stream` to process `pid`, whose lock file is in the app's folder `dir`.
    pub(super) fn new(
        stream: UnixStream,
        dir: OwnedFd,
        table: &'static Table,
        pid: Option<u32>,
    ) -> Self {
        let last = None;
        Self {
            stream,
            dir,
            table,
            pid,
            last,
        }
    }
}

impl Handed for UnixHanded {
    fn reply(&mut self) -> Reply {
        let mut byte = [0];
        while self.last != Some(TAKEN) {
            match recv(&self.stream, &mut byte, RecvFlags::DONTWAIT) {
                Ok((0, _)) if self.last.is_none() => return Reply::Taken,
                Ok((0, _)) => return Reply::Gone,
                Ok(_) => self.last = Some(byte[0]),
                Err(Errno::INTR) => {}
                Err(Errno::AGAIN) => return Reply::Waiting,
                Err(_) => return Reply::Gone,
            }
        }
        Reply::Taken
    }

    fn end(&self, wait: Duration) -> Result<(), UiError> {
        let pid = self.pid.ok_or(UiError::NoWindow)?;
        end_named(&self.dir, self.table, &self.table.lock, pid, wait)
    }
}
