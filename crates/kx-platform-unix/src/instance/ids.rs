//! Who this copy is: its process id and its effective user id. They sit apart from the command words, so no file that
//! names a command also names a process (tidy F4).

pub(super) use rustix::process::Uid;

/// This process's effective user id.
pub(super) fn user() -> Uid {
    rustix::process::geteuid()
}

/// This process's id.
pub(super) fn pid() -> u32 {
    std::process::id()
}
