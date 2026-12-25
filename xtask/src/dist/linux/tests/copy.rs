//! A copy of the app that runs in the throwaway PC: a small program under its name, which only waits.

use std::io::Read as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

/// What stands for the program: the shell, which works under any name. On some systems `sleep` and the like are one
/// program for all of them, which refuses a name it does not know.
pub(super) const PROGRAM: &str = "/bin/sh";
/// Tells that it runs, waits until its input ends, and ends well.
const WAITS: &str = "echo; read line; exit 0";

/// A copy that a test started; it ends with the test.
pub(super) struct Running {
    child: Child,
    /// Open as long as the copy has to wait.
    input: Option<ChildStdin>,
}

impl Running {
    /// Starts the copy at `program`, and goes on once it runs.
    pub fn start(program: &Path) -> Self {
        let mut child = Command::new(program)
            .args(["-c", WAITS])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let told = child.stdout.as_mut().unwrap().read_exact(&mut [0]);
        told.expect("the stand-in for KeyXtend runs on this system");
        Self { child, input }
    }

    /// The program the kernel shows for it.
    pub fn program(&self) -> String {
        let link = format!("/proc/{}/exe", self.child.id());
        let program = std::fs::read_link(link).unwrap();
        program.to_str().unwrap().to_owned()
    }

    /// True if a signal ended it. One that still waits ends well now, as its input does.
    pub fn ended(&mut self) -> bool {
        self.input = None;
        self.child.wait().is_ok_and(|s| s.signal().is_some())
    }

    /// Its process.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn runs(&mut self) -> bool {
        self.child.try_wait().unwrap().is_none()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
