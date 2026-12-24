//! One running copy per user session: a session-local named mutex, and a command window only the running copy owns.
//! The command codes, the object names and the end's aim are pure and tested everywhere; the OS calls are in `win`.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "The names, the claim rule and the end's aim serve only the Windows calls in win."
    )
)]

use kx_platform::ui::Command;

mod aim;
#[cfg(windows)]
mod win;

#[cfg(windows)]
pub use win::WinInstance;

/// Each command's code in the command message; both copies read this one table, and the names are `Command`'s.
const COMMANDS: [(Command, usize); 3] = [
    (Command::Show, 1),
    (Command::Quit, 2),
    (Command::Settings, 3),
];

/// Ends the class name of the running copy's command window.
const CLASS_TAIL: &str = ".Commands";
/// Ends the class name of the window a copy shows once it took Quit, so a later copy can end it when it stays stuck.
const ENDING_TAIL: &str = ".Ending";

/// The property that marks the command window of a copy that answers; an older version's has none.
const ANSWERS: &str = "Answers";
/// Begins the name of the property a later copy keeps on the command window while it waits for its answer.
const ASKED_HEAD: &str = "Asked.";

/// `ERROR_ALREADY_EXISTS`: the mutex was there before, so another copy holds it.
const ERROR_ALREADY_EXISTS: u32 = 183;
/// `ERROR_ACCESS_DENIED`: a copy at another level (such as elevated) holds the mutex.
const ERROR_ACCESS_DENIED: u32 = 5;

/// The code `command` travels as.
fn code(command: Command) -> usize {
    COMMANDS.iter().find(|c| c.0 == command).map_or(0, |c| c.1)
}

/// The command that travels as `code`; anything else is refused.
fn from_code(code: usize) -> Option<Command> {
    COMMANDS.iter().find(|c| c.1 == code).map(|c| c.0)
}

/// The session-local mutex name of app `app`, which the installer also looks for.
fn mutex_name(app: &str) -> String {
    crate::names::mutex(app)
}

/// The class name of app `app`'s command window.
fn class_name(app: &str) -> String {
    format!("{app}{CLASS_TAIL}")
}

/// The class name of app `app`'s ending window.
fn ending_name(app: &str) -> String {
    format!("{app}{ENDING_TAIL}")
}

/// The property that waits for the answer to the copy with process id `pid`.
fn asked_name(pid: u32) -> String {
    format!("{ASKED_HEAD}{pid}")
}

/// What the session's mutex says about this copy.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Hold {
    /// This copy made the mutex, so it is the running one.
    Ours,
    /// Another copy holds the mutex.
    Taken,
    /// Windows could not check, so this copy runs as the only one.
    Unknown,
}

/// What making the mutex means: `made` says whether Windows gave a handle, `error` is its last error.
fn hold_of(made: bool, error: u32) -> Hold {
    match (made, error) {
        (true, ERROR_ALREADY_EXISTS) | (false, ERROR_ACCESS_DENIED) => Hold::Taken,
        (true, _) => Hold::Ours,
        (false, _) => Hold::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_command_reads_back_by_code() {
        for command in Command::ALL {
            assert_eq!(from_code(code(command)), Some(command));
        }
    }

    #[test]
    fn any_other_code_is_refused() {
        for code in [0, 4, usize::MAX] {
            assert_eq!(from_code(code), None, "{code}");
        }
    }

    #[test]
    fn every_command_has_its_own_row() {
        // Exhaustive on purpose: a new command stops this test building until it is listed here and in `COMMANDS`.
        let slot = |c: Command| match c {
            Command::Show => 0,
            Command::Quit => 1,
            Command::Settings => 2,
        };
        let all = [Command::Show, Command::Quit, Command::Settings];
        assert_eq!(all.map(slot), [0, 1, 2], "each command listed once");
        assert_eq!(COMMANDS.len(), all.len());
        for command in all {
            assert_ne!(code(command), 0, "{command:?} has no row");
            assert!(COMMANDS.iter().any(|row| row.0 == command), "{command:?}");
        }
    }

    #[test]
    fn no_command_has_code_zero_and_codes_differ() {
        let mut codes: Vec<usize> = Command::ALL.map(code).to_vec();
        assert!(!codes.contains(&0), "{codes:?}");
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), Command::ALL.len());
    }

    #[test]
    fn the_mutex_is_session_local_and_both_names_follow_the_app() {
        let mutex = mutex_name("KeyXtend");
        assert!(mutex.starts_with(r"Local\"), "{mutex}");
        assert!(mutex.contains("KeyXtend") && class_name("KeyXtend").contains("KeyXtend"));
        assert_ne!(mutex_name("A"), mutex_name("B"));
        assert_ne!(class_name("A"), class_name("B"));
        assert!(ending_name("KeyXtend").contains("KeyXtend"));
        assert_ne!(ending_name("A"), class_name("A"), "two windows");
    }

    #[test]
    fn each_waiting_copy_has_its_own_property_and_none_is_the_mark() {
        assert_ne!(asked_name(1), asked_name(11));
        assert_ne!(asked_name(1), ANSWERS);
    }

    #[test]
    fn a_new_mutex_is_ours_and_one_made_before_is_taken() {
        assert_eq!(hold_of(true, 0), Hold::Ours);
        assert_eq!(hold_of(true, ERROR_ALREADY_EXISTS), Hold::Taken);
        assert_eq!(
            hold_of(false, ERROR_ACCESS_DENIED),
            Hold::Taken,
            "a copy at another level holds it"
        );
    }

    #[test]
    fn when_windows_cannot_check_the_copy_runs_alone() {
        assert_eq!(hold_of(false, 0), Hold::Unknown);
        assert_eq!(hold_of(false, ERROR_ALREADY_EXISTS), Hold::Unknown);
        assert_eq!(
            hold_of(true, ERROR_ACCESS_DENIED),
            Hold::Ours,
            "a stale error"
        );
    }

    proptest::proptest! {
        #[test]
        fn any_code_reads_without_panic(code: usize) {
            let _ = from_code(code);
        }
    }

    #[cfg(windows)]
    #[test]
    fn the_error_table_matches_windows() {
        use windows::Win32::Foundation::{
            ERROR_ACCESS_DENIED as DENIED, ERROR_ALREADY_EXISTS as EXISTS,
        };
        assert_eq!(ERROR_ALREADY_EXISTS, EXISTS.0);
        assert_eq!(ERROR_ACCESS_DENIED, DENIED.0);
    }
}
