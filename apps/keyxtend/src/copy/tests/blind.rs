//! A system that cannot reach a running copy: a plain start runs, and a named command is refused, never told done.

use super::*;
use kx_platform::absent::NoInstance;

/// Begins a copy that never waits for `command`, `named` on the command line or not.
fn begun(instance: &dyn Instance, command: Command, named: bool) -> Start {
    begin(instance, command, named, REACH, |_| {})
}

#[test]
fn a_named_command_is_refused_where_no_running_copy_is_reached() {
    for command in [Command::Show, Command::Quit] {
        assert!(
            matches!(begun(&NoInstance, command, true), Start::Blind),
            "{command:?}"
        );
    }
}

#[test]
fn a_plain_start_still_runs_there() {
    assert!(matches!(
        begun(&NoInstance, Command::Show, false),
        Start::Run { ended: false, .. }
    ));
}

#[test]
fn a_system_that_reaches_copies_begins_as_it_starts() {
    let session = FakeInstance::new();
    assert!(matches!(begun(&session, Command::Quit, true), Start::Done));
    assert!(matches!(
        begun(&session, Command::Show, true),
        Start::Run { .. }
    ));
}
