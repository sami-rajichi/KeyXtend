//! Who this copy is: its process id and its effective user id. They sit apart from the command words, so no file that
//! names a command also names a process (tidy F4).

pub(super) use rustix::process::Uid;

use std::fs::File;
use std::io::{self, Write};

/// This process's effective user id.
pub(super) fn user() -> Uid {
    rustix::process::geteuid()
}

/// This process's id.
pub(super) fn pid() -> u32 {
    std::process::id()
}

/// Writes this process's id as all that `file` holds, so a later copy knows which process to end once it hangs.
pub(super) fn write(mut file: &File) -> io::Result<()> {
    file.set_len(0)?;
    writeln!(file, "{}", pid())
}
