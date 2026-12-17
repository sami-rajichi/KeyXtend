//! The worker's start on Linux and macOS, for every job alike (ADR-0004): `keyxtend-worker` beside us, inheriting only
//! its two pipe ends and the variables `worker.toml` keeps. On Linux it can gain no right it was not started with and
//! holds at most its job's memory. The neutral host in `kx_platform::worker` drives it.

#[cfg(unix)]
mod child;
#[cfg(unix)]
mod start;
#[cfg_attr(
    target_os = "macos",
    allow(
        dead_code,
        reason = "Only Linux's `/proc` tells of a running worker; tests cover its names everywhere."
    )
)]
mod table;

#[cfg(unix)]
pub use child::UnixChild;

#[cfg(unix)]
use kx_platform::worker::{Frames, Launch, Piped, SpawnError, Spawner};
#[cfg(unix)]
use std::io::{PipeReader, PipeWriter};
use std::path::{Path, PathBuf};

/// Starts the worker program with reduced rights. It has no `Debug`, as its path may hold the user's name.
#[derive(Clone)]
pub struct UnixSpawner {
    exe: PathBuf,
}

impl UnixSpawner {
    /// The worker in `dir`, the program's own folder; the only place the product looks for it.
    #[must_use]
    pub fn beside(dir: &Path) -> Self {
        // Without its table it has no name, so each start finds the worker missing.
        let name = table::SHIPPED.as_ref().map(|t| t.program.as_str());
        Self::at(name.map(|n| dir.join(n)).unwrap_or_default())
    }

    /// The worker at `exe`; a relative path is refused at each start, so no search path is ever used.
    #[must_use]
    pub const fn at(exe: PathBuf) -> Self {
        Self { exe }
    }

    /// Starts the worker and hands back its stdin, its stdout and its process.
    ///
    /// # Errors
    /// `Missing` when the program is not an absolute path to a file; any refused step of the start, as for a worker.
    #[cfg(unix)]
    pub fn start(
        &self,
        launch: &Launch,
    ) -> Result<(PipeWriter, PipeReader, UnixChild), SpawnError> {
        if !self.exe.is_absolute() || !self.exe.is_file() {
            return Err(SpawnError::Missing);
        }
        start::start(&self.exe, launch)
    }
}

#[cfg(unix)]
impl<F: Frames> Spawner<F> for UnixSpawner {
    type Worker = Piped<UnixChild, F>;

    fn spawn(&self, launch: &Launch) -> Result<Piped<UnixChild, F>, SpawnError> {
        let (input, output, child) = self.start(launch)?;
        Piped::new(input, output, child)
    }
}
