//! One running copy per user on Linux and macOS (P15): a lock file and a Unix socket in the app's folder inside the
//! user's runtime folder. The table, the socket's commands and the hand-over are pure and tested everywhere; the calls
//! each system has its own way for are in `peer`.

#[cfg(unix)]
mod end;
#[cfg(unix)]
mod handed;
#[cfg(unix)]
mod ids;
#[cfg(unix)]
mod listen;
#[cfg(unix)]
mod peer;
#[cfg(unix)]
mod unix;

#[cfg(unix)]
pub use unix::UnixInstance;

use kx_module_api::HostOs;
use kx_platform::ui::{Asked, Command, UiError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use thiserror::Error;

/// The table, compiled in so it is never read from disk.
const TABLE: &str = include_str!("instance.toml");

/// The most bytes a process id file holds: the digits of the largest id and a line end.
const PID_CAP: u64 = u32::MAX.ilog10() as u64 + 2;

/// The shipped table; tests prove it parses, and one that does not leaves the app running unchecked.
static SHIPPED: LazyLock<Option<Table>> = LazyLock::new(|| toml::from_str(TABLE).ok());

/// The one-copy table as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    runtime: BTreeMap<String, String>,
    file_mode: u32,
    lock: String,
    socket: String,
    ending: String,
    read_ms: u64,
    proc: Proc,
}

/// Where Linux shows a process's program.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(
    not(target_os = "linux"),
    allow(dead_code, reason = "Only Linux shows a process as files.")
)]
struct Proc {
    root: PathBuf,
    me: String,
    exe: String,
    gone: String,
}

/// Why the one-copy check is off for this run; the app then runs as the only copy.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum RuntimeError {
    /// The environment names no absolute runtime folder.
    #[error("no runtime folder is set, so a second copy is not stopped")]
    NoRuntimeDir,
    /// The compiled-in table does not parse.
    #[error("the one-copy table does not parse")]
    Table,
}

/// The shipped table, when it parses.
fn table() -> Option<&'static Table> {
    SHIPPED.as_ref()
}

/// Every place the one-copy check uses; the lock and the ending mark are opened by name in the app's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Paths {
    root: PathBuf,
    app: String,
    socket: PathBuf,
}

impl Paths {
    /// The places for app `app` inside the runtime folder `runtime`, which must be an absolute path.
    fn of(table: &Table, runtime: Option<OsString>, app: &str) -> Result<Self, RuntimeError> {
        let root = runtime.map(PathBuf::from).filter(|p| p.is_absolute());
        let root = root.ok_or(RuntimeError::NoRuntimeDir)?;
        Ok(Self {
            socket: root.join(app).join(&table.socket),
            app: app.to_owned(),
            root,
        })
    }
}

impl Table {
    /// The variable that names this system's runtime folder.
    fn runtime(&self) -> Option<&str> {
        self.runtime
            .get(HostOs::current().name())
            .map(String::as_str)
    }

    /// How long the running copy waits for a connected copy's command.
    fn read(&self) -> Duration {
        Duration::from_millis(self.read_ms)
    }
}

/// The command whose shared name is exactly `bytes`; anything else is refused.
fn decode(bytes: &[u8]) -> Option<Command> {
    Command::ALL
        .into_iter()
        .find(|c| c.name().as_bytes() == bytes)
}

/// The most bytes the running copy reads from one connection: one past the longest name, so a longer one shows.
fn limit() -> usize {
    let longest = Command::ALL.map(|c| c.name().len()).into_iter().max();
    longest.unwrap_or(0).saturating_add(1)
}

/// The process id a pid file's `text` holds: digits alone, then at most a line end; never 0 or past `i32::MAX`.
fn parse_pid(text: &str) -> Option<u32> {
    let digits = text.strip_suffix('\n').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let pid = digits.parse::<i32>().ok()?;
    u32::try_from(pid).ok().filter(|p| *p != 0)
}

/// How a failed reach of the running copy reads: no socket, or none listening, is `NoWindow`; anything else is
/// `Refused` with the OS's code.
fn reach_error(kind: ErrorKind, code: Option<i32>) -> UiError {
    match kind {
        ErrorKind::NotFound | ErrorKind::ConnectionRefused => UiError::NoWindow,
        _ => UiError::Refused(code.unwrap_or_default()),
    }
}

/// Called with each command a later copy hands over.
type OnCommand = Box<dyn Fn(Asked) + Send>;
/// Where the running copy keeps its listener, shared with the socket's thread.
type Slot = Arc<Mutex<Option<OnCommand>>>;

/// Locks `m`; a listener swap leaves nothing half changed, so a poisoned lock is still used.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Calls the listener with what a later copy `asked` outside the lock, so it may wait for a thread that calls `listen`.
/// A panic stays on the socket's thread, and a listener set during the call wins.
fn heard(slot: &Slot, asked: Asked) {
    let Some(on) = lock(slot).take() else {
        return;
    };
    let _ = catch_unwind(AssertUnwindSafe(|| on(asked)));
    let mut now = lock(slot);
    if now.is_none() {
        *now = Some(on);
    }
}

#[cfg(test)]
mod tests;
