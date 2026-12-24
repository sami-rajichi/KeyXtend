//! The system side of the one running copy: the lock that makes a copy the running one, whose file names its process,
//! its claim, and a later copy's command over the socket. The lock is `flock`, so the kernel lets go of it when a copy
//! crashes.

use super::handed::UnixHanded;
use super::listen::Listener;
use super::{OnCommand, Paths, RuntimeError, Slot, Table, end, ids, lock, reach_error, table};
use crate::folder;
use kx_platform::owned;
use kx_platform::ui::{Claim, Command, Handed, Instance, Running, UiError};
use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// One running copy per user, named after the app; this user's runtime folder stands for the session.
#[derive(Debug)]
pub struct UnixInstance {
    paths: Paths,
    table: &'static Table,
}

impl UnixInstance {
    /// The instance of app `app`, in the runtime folder the environment names.
    ///
    /// # Errors
    /// `NoRuntimeDir` without an absolute runtime folder, `Table` when the compiled-in table does not parse.
    pub fn new(app: &str) -> Result<Self, RuntimeError> {
        let table = table().ok_or(RuntimeError::Table)?;
        Self::within(table, table.runtime().and_then(std::env::var_os), app)
    }

    /// The instance of app `app` inside the runtime folder `runtime`, by `table`.
    pub(crate) fn within(
        table: &'static Table,
        runtime: Option<OsString>,
        app: &str,
    ) -> Result<Self, RuntimeError> {
        let paths = Paths::of(table, runtime, app)?;
        Ok(Self { paths, table })
    }
}

impl UnixInstance {
    /// The app's folder, made if missing, checked through its handle.
    fn folder(&self, making: bool) -> io::Result<OwnedFd> {
        let (root, app) = (&self.paths.root, &self.paths.app);
        let mode = owned::mode().ok_or(ErrorKind::InvalidData)?;
        if making {
            folder::make(root, app, mode)
        } else {
            folder::check(root, app, mode)
        }
    }
}

impl Instance for UnixInstance {
    fn claim(&self) -> Result<Box<dyn Claim>, Running> {
        let held = self.folder(true).and_then(|dir| {
            let file = hold(&dir, self.table)?;
            Ok(file.map(|file| Held { dir, file }))
        });
        let lock = match held {
            Ok(Some(held)) => Ok(held),
            Ok(None) => return Err(Running),
            Err(e) => Err(code(&e)),
        };
        if let Ok(held) = &lock {
            // Holding the lock, any socket or ending mark left is a crashed copy's.
            for stale in [&self.table.socket, &self.table.ending] {
                let _ = folder::remove(&held.dir, stale);
            }
        }
        Ok(Box::new(UnixClaim {
            paths: self.paths.clone(),
            table: self.table,
            lock,
            slot: Slot::default(),
            listener: None,
            marked: false,
        }))
    }

    fn hand(&self, command: Command) -> Result<Box<dyn Handed>, UiError> {
        let failed = |e: io::Error| reach_error(e.kind(), e.raw_os_error());
        let dir = self.folder(false).map_err(failed)?;
        let pid = end::named(&dir, &self.table.lock);
        let mut stream = UnixStream::connect(&self.paths.socket).map_err(failed)?;
        stream
            .write_all(command.name().as_bytes())
            .map_err(failed)?;
        stream.shutdown(Shutdown::Write).map_err(failed)?;
        Ok(Box::new(UnixHanded::new(stream, dir, self.table, pid)))
    }

    fn end_stuck(&self, wait: Duration) -> Result<(), UiError> {
        let dir = self.folder(false).map_err(|_| UiError::NoWindow)?;
        end::end_stuck(&dir, self.table, wait)
    }
}

/// Opens the lock file in the app's folder `dir`, takes its lock and writes this process's id in it, without which a
/// later copy can never end this one: `Some` when this copy holds it, `None` when another copy does.
fn hold(dir: &OwnedFd, table: &Table) -> io::Result<Option<File>> {
    let file = folder::create(dir, &table.lock, table.file_mode, false)?;
    match file.try_lock() {
        Ok(()) => {
            let _ = ids::write(&file);
            Ok(Some(file))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// The OS's code for `e`, or 0 when it gave none.
fn code(e: &io::Error) -> i32 {
    e.raw_os_error().unwrap_or_default()
}

/// The app's folder, held open, and the lock file, kept open for the lock this copy holds.
struct Held {
    dir: OwnedFd,
    file: File,
}

/// The running copy's claim: the lock, or why it could not be checked, the socket once it listens, and the ending mark
/// once deaf.
struct UnixClaim {
    paths: Paths,
    table: &'static Table,
    lock: Result<Held, i32>,
    slot: Slot,
    listener: Option<Listener>,
    marked: bool,
}

impl Claim for UnixClaim {
    /// The first call opens the socket, heard on its own thread, where `on` runs; a later call replaces `on`. Without
    /// the lock it refuses, so it never takes another copy's socket.
    fn listen(&mut self, on: OnCommand) -> Result<(), UiError> {
        let earlier = lock(&self.slot).replace(on);
        if self.listener.is_some() {
            return Ok(());
        }
        let started = match &self.lock {
            Ok(_) => Listener::start(&self.paths.socket, self.table, Slot::clone(&self.slot))
                .map_err(|e| UiError::Refused(code(&e))),
            Err(why) => Err(UiError::Refused(*why)),
        };
        match started {
            Ok(listener) => self.listener = Some(listener),
            Err(e) => {
                *lock(&self.slot) = earlier;
                return Err(e);
            }
        }
        Ok(())
    }

    /// Closes the socket as a drop does and lets go of the listener, keeping the lock. It then writes the ending mark,
    /// without which a later copy can only wait, never end this one.
    fn deafen(&mut self) {
        if let Some(listener) = self.listener.take() {
            listener.stop();
        }
        let gone = lock(&self.slot).take();
        drop(gone);
        let Ok(held) = &self.lock else {
            return;
        };
        if !self.marked {
            match mark(held, self.table) {
                Ok(()) => self.marked = true,
                Err(e) => tracing::warn!(
                    error = %e,
                    "no ending mark, so a later copy cannot end this one if it sticks"
                ),
            }
        }
    }
}

/// Writes this process's id to the ending mark in the held folder, the user's alone, never through a link.
fn mark(held: &Held, table: &Table) -> io::Result<()> {
    ids::write(&folder::create(
        &held.dir,
        &table.ending,
        table.file_mode,
        true,
    )?)
}

impl Drop for UnixClaim {
    fn drop(&mut self) {
        if let Some(listener) = self.listener.take() {
            listener.stop();
        }
        if let (Ok(held), true) = (&self.lock, self.marked) {
            match folder::remove(&held.dir, &self.table.ending) {
                Err(e) if e.kind() != ErrorKind::NotFound => {
                    tracing::warn!(error = %e, "the ending mark was not removed");
                }
                _ => {}
            }
        }
        // The lock goes last, so a later copy never meets this copy's socket or mark. It is let go of by name, as a
        // worker that is just starting holds our open files for a moment.
        if let Ok(held) = std::mem::replace(&mut self.lock, Err(0))
            && let Err(e) = held.file.unlock()
        {
            tracing::warn!(error = %e, "the running copy's lock ends with this process");
        }
    }
}
