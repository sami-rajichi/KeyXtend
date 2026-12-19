//! One start of the worker: its pipes, the variables it keeps, and the process itself, made by `posix_spawn` with every
//! other file of ours closed. On Linux a thread that gave up new rights makes it, so it inherits that for good, and its
//! memory is capped before the first ask is written.

use super::UnixChild;
#[cfg(target_os = "linux")]
use super::child::reduced;
use super::table::{SHIPPED, Table};
use kx_platform::worker::{Launch, SpawnError};
use rustix::io::Errno;
use rustix::process::Pid;
use std::ffi::{CString, OsString, c_int, c_short};
use std::io::{self, PipeReader, PipeWriter};
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::{ptr, thread};

/// The starting thread's name.
const THREAD: &str = "kx-worker-start";
/// The first file number past the three every program gets.
#[cfg(target_os = "linux")]
const FIRST_OTHER: c_int = 3;
/// The bytes in a MB.
#[cfg(target_os = "linux")]
const MB: u64 = 1 << 20;

/// What the new process gets, as C reads it.
struct Given {
    exe: CString,
    args: Vec<CString>,
    vars: Vec<CString>,
    null: CString,
}

impl Given {
    /// `exe` with the arguments of `launch` and the variables of ours `t` keeps; a text C cannot read is refused.
    fn new(t: &Table, exe: &Path, launch: &Launch) -> Result<Self, SpawnError> {
        let text = |bytes: Vec<u8>| {
            CString::new(bytes).map_err(|_| refused("read its name", Errno::INVAL))
        };
        let path = exe.as_os_str().as_bytes().to_vec();
        let args = launch.args.iter().map(|a| a.clone().into_bytes());
        let var = |(mut name, value): (OsString, OsString)| {
            name.push("=");
            name.push(value);
            text(name.into_vec())
        };
        Ok(Self {
            exe: text(path.clone())?,
            args: [path]
                .into_iter()
                .chain(args)
                .map(text)
                .collect::<Result<_, _>>()?,
            vars: t
                .vars(std::env::vars_os())
                .into_iter()
                .map(var)
                .collect::<Result<_, _>>()?,
            null: text(t.null.clone().into_bytes())?,
        })
    }
}

/// Starts `exe` as `launch` says, and hands back its stdin, its stdout and its process.
pub(super) fn start(
    exe: &Path,
    launch: &Launch,
) -> Result<(PipeWriter, PipeReader, UnixChild), SpawnError> {
    let t = SHIPPED.as_ref().ok_or(SpawnError::Missing)?;
    let given = Given::new(t, exe, launch)?;
    let pipe = || io::pipe().map_err(|e| refused_io("make a pipe", &e));
    let ((its_in, ours_in), (ours_out, its_out)) = (pipe()?, pipe()?);
    let ends = (its_in.as_raw_fd(), its_out.as_raw_fd());
    let pid = thread::scope(|s| {
        let made = thread::Builder::new().name(THREAD.to_owned());
        let made = made.spawn_scoped(s, || humbled(&given, ends));
        let made = made.map_err(|_| SpawnError::Thread)?;
        made.join().map_err(|_| SpawnError::Thread)?
    })?;
    let child = UnixChild::new(pid, || limited(pid, launch.memory_mb))?;
    Ok((ours_in, ours_out, child))
}

/// Caps the memory process `pid` may write to, before it was asked anything, and checks that it can gain no right.
#[cfg(target_os = "linux")]
fn limited(pid: Pid, memory_mb: u32) -> Result<(), SpawnError> {
    use rustix::process::{Resource, Rlimit, prlimit};
    let most = Some(u64::from(memory_mb) * MB);
    let both = Rlimit {
        current: most,
        maximum: most,
    };
    prlimit(Some(pid), Resource::Data, both).map_err(|e| refused("cap its memory", e))?;
    reduced(pid).then_some(()).ok_or(SpawnError::Rights)
}

/// macOS has neither limit; the worker's own budgets bound what it reads.
#[cfg(not(target_os = "linux"))]
#[allow(
    clippy::unnecessary_wraps,
    reason = "Linux refuses a worker it cannot limit."
)]
fn limited(_: Pid, _: u32) -> Result<(), SpawnError> {
    Ok(())
}

/// Makes the process from this thread, which on Linux first gives up any new right, as its children then do.
fn humbled(given: &Given, ends: (RawFd, RawFd)) -> Result<Pid, SpawnError> {
    #[cfg(target_os = "linux")]
    rustix::thread::set_no_new_privs(true).map_err(|e| refused("give up new rights", e))?;
    spawn(given, ends)
}

/// The steps between our files and the new process's.
struct Files(libc::posix_spawn_file_actions_t);

impl Files {
    /// `input` as its stdin, `output` as its stdout, nothing on stderr, and no other file of ours.
    #[allow(unsafe_code, reason = "Fills the C library's own list of file steps.")]
    fn new(input: RawFd, output: RawFd, null: &CString) -> Result<Self, SpawnError> {
        let mut list = MaybeUninit::uninit();
        let step = |code: c_int| checked("say which files it gets", code);
        // SAFETY: a local for the C library to set up.
        step(unsafe { libc::posix_spawn_file_actions_init(list.as_mut_ptr()) })?;
        // SAFETY: the call above set it up; `Drop` ends it once.
        let mut files = Self(unsafe { list.assume_init() });
        let at = &raw mut files.0;
        // SAFETY: a live list, two open files of ours, and a path that outlives the call, which copies it.
        unsafe {
            step(libc::posix_spawn_file_actions_adddup2(
                at,
                input,
                libc::STDIN_FILENO,
            ))?;
            step(libc::posix_spawn_file_actions_adddup2(
                at,
                output,
                libc::STDOUT_FILENO,
            ))?;
            let (err, path) = (libc::STDERR_FILENO, null.as_ptr());
            step(libc::posix_spawn_file_actions_addopen(
                at,
                err,
                path,
                libc::O_WRONLY,
                0,
            ))?;
            #[cfg(target_os = "linux")]
            step(libc::posix_spawn_file_actions_addclosefrom_np(
                at,
                FIRST_OTHER,
            ))?;
        }
        Ok(files)
    }
}

impl Drop for Files {
    #[allow(unsafe_code, reason = "Ends the list `new` set up.")]
    fn drop(&mut self) {
        // SAFETY: `new` set the list up, and it ends here alone.
        unsafe { libc::posix_spawn_file_actions_destroy(&raw mut self.0) };
    }
}

/// How the new process starts: no signal blocked or ignored by us, and on macOS no file but those named.
struct Ways(libc::posix_spawnattr_t);

/// The flags of `Ways`.
#[cfg(target_os = "macos")]
const FLAGS: c_int = libc::POSIX_SPAWN_SETSIGMASK | libc::POSIX_SPAWN_CLOEXEC_DEFAULT;
#[cfg(not(target_os = "macos"))]
const FLAGS: c_int = libc::POSIX_SPAWN_SETSIGMASK;

impl Ways {
    #[allow(unsafe_code, reason = "Fills the C library's own start settings.")]
    fn new() -> Result<Self, SpawnError> {
        let step = |code: c_int| checked("say how it starts", code);
        let (mut ways, mut none) = (MaybeUninit::uninit(), MaybeUninit::uninit());
        // SAFETY: two locals for the C library to set up.
        unsafe {
            step(libc::posix_spawnattr_init(ways.as_mut_ptr()))?;
            libc::sigemptyset(none.as_mut_ptr());
        }
        // SAFETY: the call above set it up; `Drop` ends it once.
        let mut ways = Self(unsafe { ways.assume_init() });
        let flags =
            c_short::try_from(FLAGS).map_err(|_| refused("say how it starts", Errno::INVAL))?;
        // SAFETY: live settings and the empty set made above.
        unsafe {
            step(libc::posix_spawnattr_setsigmask(
                &raw mut ways.0,
                none.as_ptr(),
            ))?;
            step(libc::posix_spawnattr_setflags(&raw mut ways.0, flags))?;
        }
        Ok(ways)
    }
}

impl Drop for Ways {
    #[allow(unsafe_code, reason = "Ends the settings `new` set up.")]
    fn drop(&mut self) {
        // SAFETY: `new` set them up, and they end here alone.
        unsafe { libc::posix_spawnattr_destroy(&raw mut self.0) };
    }
}

/// Makes the process from `given`, its stdin and stdout from `ends`.
#[allow(unsafe_code, reason = "Starts the worker's process.")]
fn spawn(given: &Given, (input, output): (RawFd, RawFd)) -> Result<Pid, SpawnError> {
    let (files, ways) = (Files::new(input, output, &given.null)?, Ways::new()?);
    let list = |all: &[CString]| -> Vec<*mut libc::c_char> {
        let each = all.iter().map(|c| c.as_ptr().cast_mut());
        each.chain([ptr::null_mut()]).collect()
    };
    let (args, vars) = (list(&given.args), list(&given.vars));
    let mut pid = 0;
    let exe = given.exe.as_ptr();
    // SAFETY: every pointer is to a live local or to `given`, which outlive the call; both lists end with a null, and
    // the C library writes to neither.
    let code = unsafe {
        libc::posix_spawn(
            &raw mut pid,
            exe,
            &raw const files.0,
            &raw const ways.0,
            args.as_ptr(),
            vars.as_ptr(),
        )
    };
    if code == libc::ENOENT {
        return Err(SpawnError::Missing);
    }
    checked("start the worker", code)?;
    Pid::from_raw(pid).ok_or(refused("start the worker", Errno::SRCH))
}

/// `Ok` for a C library call that gave 0, else a refusal of `step` with its error code.
fn checked(step: &'static str, code: c_int) -> Result<(), SpawnError> {
    if code == 0 {
        return Ok(());
    }
    Err(SpawnError::Refused { step, code })
}

/// A refusal of `step` that keeps the system's error code.
fn refused(step: &'static str, e: Errno) -> SpawnError {
    let code = e.raw_os_error();
    SpawnError::Refused { step, code }
}

/// A refusal of `step` by a standard library call.
fn refused_io(step: &'static str, e: &io::Error) -> SpawnError {
    let code = e.raw_os_error().unwrap_or_default();
    SpawnError::Refused { step, code }
}
