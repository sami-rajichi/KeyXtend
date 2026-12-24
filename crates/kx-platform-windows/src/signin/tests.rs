//! The rules over a stand-in registry: which entry starts this copy, what Windows' marks mean, and that only the
//! person's own entry for this copy is ever written or deleted.

use super::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// This copy's program, and another one's.
const HERE: &str = r"C:\Program Files\KeyXtend\keyxtend.exe";
const ELSEWHERE: &str = r"E:\KeyXtend\keyxtend.exe";
/// Marks as a Windows 11 PC holds them: on, on again, off with its time, and off with none; then the Startup page's
/// own on and off for a machine entry, as the owner's PC held them on 2026-12-21.
const ON: [u8; 12] = [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const ON_AGAIN: [u8; 12] = [6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const OFF: [u8; 12] = [3, 0, 0, 0, 0x21, 0xD5, 0x43, 0xA0, 0x87, 0x96, 0xDB, 0x01];
const OFF_NO_TIME: [u8; 12] = [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const PAGE_ON: [u8; 12] = [0; 12];
const PAGE_OFF: [u8; 12] = [1, 0, 0, 0, 0x93, 0xCA, 0xD3, 0x99, 0x52, 0x91, 0xDD, 0x01];

/// The entries and marks by hive, and the refusal while the test sets one.
#[derive(Default)]
struct Held {
    entries: BTreeMap<bool, String>,
    marks: BTreeMap<bool, Vec<u8>>,
    refusal: Option<UiError>,
}

/// A registry holding only the two keys' values of our name.
#[derive(Default)]
struct Standin(Mutex<Held>);

impl Standin {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The map key of `hive`: true for the whole PC's.
    fn at(hive: Hive) -> bool {
        hive == Hive::Machine
    }

    /// Fails on a key or a name the table does not give.
    fn known(key: &str, name: &str, want: &str) {
        assert_eq!((key, name), (want, table().value.as_str()));
    }
}

impl Store for Standin {
    fn text(&self, hive: Hive, key: &str, name: &str, _: usize) -> Result<Option<String>, UiError> {
        Self::known(key, name, &table().keys.run);
        let held = self.held();
        held.refusal.map_or(Ok(()), Err)?;
        Ok(held.entries.get(&Self::at(hive)).cloned())
    }

    fn first(&self, hive: Hive, key: &str, name: &str, most: usize) -> Result<Option<u8>, UiError> {
        Self::known(key, name, &table().keys.marks);
        let held = self.held();
        let mark = held.marks.get(&Self::at(hive));
        if mark.is_some_and(|m| m.len() > most) {
            return Err(UiError::Refused(5));
        }
        Ok(mark.and_then(|m| m.first().copied()))
    }

    fn set(&self, key: &str, name: &str, text: &str) -> Result<(), UiError> {
        Self::known(key, name, &table().keys.run);
        let mut held = self.held();
        held.refusal.map_or(Ok(()), Err)?;
        held.entries.insert(Self::at(Hive::User), text.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str, name: &str) -> Result<(), UiError> {
        Self::known(key, name, &table().keys.run);
        self.held().entries.remove(&Self::at(Hive::User));
        Ok(())
    }
}

/// The shipped table.
fn table() -> &'static Table {
    TABLE.as_ref().expect("the shipped table reads")
}

/// The text of the entry that starts `program`.
fn ours(program: &str) -> String {
    entry::of(program).expect("the table reads").command
}

/// The port for the program at `HERE`.
fn port() -> WinSignIn<Standin> {
    WinSignIn::new(Standin::default(), Some(PathBuf::from(HERE)))
}

/// Puts an entry that starts `program` in `hive`.
fn enter(p: &WinSignIn<Standin>, hive: Hive, program: &str) {
    hand_made(p, hive, &ours(program));
}

/// Puts `mark` in `hive`.
fn mark(p: &WinSignIn<Standin>, hive: Hive, mark: &[u8]) {
    let mark = (Standin::at(hive), mark.to_vec());
    p.store.held().marks.extend([mark]);
}

#[test]
fn the_entry_quotes_the_program_and_gives_the_flag() {
    let entry = entry::of(HERE).expect("the table reads");
    assert_eq!(entry.key, r"Software\Microsoft\Windows\CurrentVersion\Run");
    assert_eq!(entry.value, "KeyXtend");
    assert_eq!(
        entry.command,
        r#""C:\Program Files\KeyXtend\keyxtend.exe" --sign-in"#
    );
}

#[test]
fn either_hives_entry_for_this_copy_starts_it() {
    for hive in Hive::ALL {
        let p = port();
        assert!(p.offered());
        assert_eq!(p.state(), Ok(SignInState::Absent));
        enter(&p, hive, &HERE.to_uppercase());
        assert_eq!(p.state(), Ok(SignInState::Starts), "{hive:?}, any case");
        enter(&p, hive, ELSEWHERE);
        assert_eq!(p.state(), Ok(SignInState::Absent), "{hive:?}, not ours");
    }
}

/// Puts `text` as `hive`'s entry.
fn hand_made(p: &WinSignIn<Standin>, hive: Hive, text: &str) {
    let entry = (Standin::at(hive), text.to_owned());
    p.store.held().entries.extend([entry]);
}

/// An entry somebody wrote by hand gives no flag, so it starts this copy whatever the person's setting says.
#[test]
fn an_entry_without_the_flag_starts_this_copy_always() {
    let quoted = format!("\"{HERE}\"");
    for text in [
        quoted.clone(),
        format!("{quoted} --show"),
        HERE.to_uppercase(),
    ] {
        for hive in Hive::ALL {
            let p = port();
            hand_made(&p, hive, &text);
            assert_eq!(p.state(), Ok(SignInState::Always), "{text}");
            p.remove().unwrap();
            let left = [SignInState::Always, SignInState::Absent][usize::from(hive == Hive::User)];
            assert_eq!(p.state(), Ok(left), "{text}: only the person's own goes");
        }
    }
}

#[test]
fn one_entry_without_the_flag_outweighs_the_other_hives() {
    let p = port();
    enter(&p, Hive::Machine, HERE);
    hand_made(&p, Hive::User, HERE);
    assert_eq!(p.state(), Ok(SignInState::Always));
    p.remove().unwrap();
    assert_eq!(p.state(), Ok(SignInState::Starts));
}

#[test]
fn a_command_that_only_begins_like_ours_starts_another_program() {
    let p = port();
    for text in [
        format!("{HERE}.bak"),
        format!("\"{HERE}.old\" --sign-in"),
        format!("\"{HERE}"),
        "--sign-in".to_owned(),
        String::new(),
    ] {
        hand_made(&p, Hive::User, &text);
        assert_eq!(p.state(), Ok(SignInState::Absent), "{text}");
    }
}

/// ADR-0110: a mark in a form this version does not know counts by its first byte alone.
#[test]
fn a_longer_mark_counts_by_its_first_byte() {
    let p = port();
    enter(&p, Hive::User, HERE);
    for (first, want) in [(3, SignInState::TurnedOff), (2, SignInState::Starts)] {
        mark(&p, Hive::User, &[first; 40]);
        assert_eq!(p.state(), Ok(want), "{first}");
    }
}

/// ADR-0110: Windows keeps an entry's mark in the entry's own hive, so one left alone in the other hive says nothing.
#[test]
fn a_mark_counts_only_for_the_entry_in_its_own_hive() {
    for entry in Hive::ALL {
        for marked in Hive::ALL {
            let p = port();
            enter(&p, entry, HERE);
            for on in [ON, ON_AGAIN, PAGE_ON] {
                mark(&p, marked, &on);
                assert_eq!(p.state(), Ok(SignInState::Starts), "{entry:?} {marked:?}");
            }
            let want = [SignInState::Starts, SignInState::TurnedOff][usize::from(entry == marked)];
            for off in [OFF, OFF_NO_TIME, PAGE_OFF] {
                mark(&p, marked, &off);
                assert_eq!(p.state(), Ok(want), "{entry:?} {marked:?}");
            }
            enter(&p, marked, HERE);
            assert_eq!(p.state(), Ok(want), "{entry:?} {marked:?}, two entries");
            mark(&p, entry, &OFF);
            assert_eq!(p.state(), Ok(SignInState::TurnedOff), "both off");
        }
    }
}

#[test]
fn an_empty_mark_turns_nothing_off_and_a_mark_alone_is_no_entry() {
    let p = port();
    mark(&p, Hive::User, &OFF);
    assert_eq!(p.state(), Ok(SignInState::Absent));
    enter(&p, Hive::User, HERE);
    mark(&p, Hive::User, &[]);
    assert_eq!(p.state(), Ok(SignInState::Starts));
}

#[test]
fn adding_writes_the_persons_own_entry_and_leaves_the_marks() {
    let p = port();
    mark(&p, Hive::User, &OFF);
    p.add().unwrap();
    assert_eq!(p.store.held().entries, [(false, ours(HERE))].into());
    assert_eq!(p.state(), Ok(SignInState::TurnedOff), "never undone");
    assert_eq!(p.store.held().marks[&false], OFF);
}

#[test]
fn removing_takes_only_the_persons_own_entry_for_this_copy() {
    let p = port();
    for hive in Hive::ALL {
        enter(&p, hive, HERE);
    }
    p.remove().unwrap();
    assert_eq!(p.state(), Ok(SignInState::Starts), "the installer's stays");
    assert!(!p.store.held().entries.contains_key(&false));
    enter(&p, Hive::User, ELSEWHERE);
    p.remove().unwrap();
    assert!(
        p.store.held().entries.contains_key(&false),
        "another copy's"
    );
}

/// The entry holds the person's choice, and its mark would stay behind without it.
#[test]
fn removing_leaves_an_entry_the_person_turned_off() {
    let p = port();
    enter(&p, Hive::User, HERE);
    mark(&p, Hive::User, &OFF);
    p.remove().unwrap();
    assert_eq!(p.state(), Ok(SignInState::TurnedOff), "alone");
    for (whole, want) in [
        (ours(HERE), SignInState::Starts),
        (format!("\"{HERE}\""), SignInState::Always),
    ] {
        hand_made(&p, Hive::Machine, &whole);
        assert_eq!(p.state(), Ok(want), "{whole}");
        p.remove().unwrap();
        assert!(p.store.held().entries.contains_key(&false), "{whole}");
        assert_eq!(p.state(), Ok(want), "{whole}");
    }
}

/// A mark that cannot be read tells no choice, so the click to off still ends the start.
#[test]
fn removing_takes_an_entry_whose_mark_is_refused() {
    let p = port();
    enter(&p, Hive::User, HERE);
    mark(&p, Hive::User, &vec![3; table().limits.mark_bytes + 1]);
    assert!(p.state().is_err());
    p.remove().unwrap();
    assert_eq!(p.state(), Ok(SignInState::Absent));
}

#[test]
fn a_path_too_long_for_windows_is_refused_before_it_is_written() {
    let long = PathBuf::from(format!(r"C:\{}\keyxtend.exe", "x".repeat(260)));
    let p = WinSignIn::new(Standin::default(), Some(long));
    assert!(p.add().is_err());
    assert!(p.store.held().entries.is_empty());
}

#[test]
fn a_refusal_is_told_and_an_unknown_program_offers_nothing() {
    let p = port();
    p.store.held().refusal = Some(UiError::Refused(5));
    assert_eq!(p.state(), Err(UiError::Refused(5)));
    assert_eq!(p.add(), Err(UiError::Refused(5)));
    assert_eq!(p.remove(), Err(UiError::Refused(5)));
    let none = WinSignIn::new(Standin::default(), None);
    assert!(!none.offered() && !none.adds_at_first());
    assert!(none.state().is_err() && none.add().is_err());
}
