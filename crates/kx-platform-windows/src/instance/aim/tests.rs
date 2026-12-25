//! The end's aim over a fake desktop: every ending window is tried in turn, and only a process that is a copy of ours
//! and still shows its window once opened is ended, the first one found.

use super::*;
use std::cell::RefCell;

/// The fake desk ends at once, so the wait never matters.
const WAIT: Duration = Duration::ZERO;

/// A fake desktop: each ending window's owner by place, the processes that are ours, and what was ended.
#[derive(Default)]
struct Desk {
    owners: RefCell<Vec<Option<u32>>>,
    ours: Vec<u32>,
    /// A process whose window goes as it is opened, as one that exits right then would.
    gone_on_open: Option<u32>,
    ended: RefCell<Vec<u32>>,
}

impl Os for Desk {
    type Window = usize;
    type Process = u32;

    fn next(&self, after: Option<usize>) -> Option<usize> {
        let at = after.map_or(0, |a| a + 1);
        (at < self.owners.borrow().len()).then_some(at)
    }

    fn owner(&self, window: usize) -> Option<u32> {
        self.owners.borrow()[window]
    }

    fn open(&self, pid: u32) -> Option<u32> {
        if self.gone_on_open == Some(pid) {
            let mut owners = self.owners.borrow_mut();
            owners
                .iter_mut()
                .filter(|o| **o == Some(pid))
                .for_each(|o| *o = None);
        }
        Some(pid)
    }

    fn ours(&self, pid: u32) -> bool {
        self.ours.contains(&pid)
    }

    fn end(&self, process: &u32, _wait: Duration) {
        self.ended.borrow_mut().push(*process);
    }
}

/// A desk whose ending windows belong to `owners`, in order, where the processes in `ours` are copies of ours.
fn desk(owners: &[u32], ours: &[u32]) -> Desk {
    Desk {
        owners: RefCell::new(owners.iter().map(|&p| Some(p)).collect()),
        ours: ours.to_vec(),
        ..Desk::default()
    }
}

#[test]
fn a_fake_ending_window_found_first_does_not_hide_the_stuck_copy() {
    let d = desk(&[9, 7], &[7]);
    assert_eq!(end_first(&d, WAIT), Ok(()));
    assert_eq!(*d.ended.borrow(), [7]);
}

#[test]
fn a_window_gone_by_the_open_is_not_ended() {
    let d = Desk {
        gone_on_open: Some(7),
        ..desk(&[7], &[7])
    };
    assert_eq!(end_first(&d, WAIT), Err(UiError::NoWindow));
    assert!(d.ended.borrow().is_empty(), "its id may be another's now");
}

#[test]
fn only_the_first_stuck_copy_found_is_ended() {
    let d = desk(&[7, 8], &[7, 8]);
    assert_eq!(end_first(&d, WAIT), Ok(()));
    assert_eq!(*d.ended.borrow(), [7]);
}

#[test]
fn only_the_copy_behind_the_window_that_never_answered_is_ended() {
    let d = desk(&[7, 8], &[7, 8]);
    assert_eq!(end_one(&d, 1, WAIT), Ok(()));
    assert_eq!(*d.ended.borrow(), [8]);
}

#[test]
fn a_window_of_another_program_or_one_gone_by_the_open_ends_nobody() {
    let gone = Desk {
        gone_on_open: Some(7),
        ..desk(&[7], &[7])
    };
    for d in [desk(&[9], &[7]), gone] {
        assert_eq!(end_one(&d, 0, WAIT), Err(UiError::NoWindow));
        assert!(d.ended.borrow().is_empty());
    }
}

#[test]
fn with_no_ending_window_of_ours_nothing_is_ended() {
    for d in [desk(&[], &[7]), desk(&[9], &[7])] {
        assert_eq!(end_first(&d, WAIT), Err(UiError::NoWindow));
        assert!(d.ended.borrow().is_empty());
    }
}

#[test]
fn a_program_path_matches_without_case_only() {
    let ours = r"C:\Program Files\KeyXtend\keyxtend.exe";
    assert!(same_path(ours, r"c:\program files\keyxtend\KEYXTEND.EXE"));
    assert!(!same_path(ours, r"C:\Program Files\Other\keyxtend.exe"));
}
