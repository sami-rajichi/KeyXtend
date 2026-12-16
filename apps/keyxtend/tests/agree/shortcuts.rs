//! The shortcuts agree with the Windows table, which alone lists them: every id on the default pages has a Windows
//! entry, every id Windows knows has its name in English, French and Arabic, every key name it sends reads in all
//! three as keyboards print it, and the keyboard tests' copy of the table is the table.

// The keyboard module's tests copy the table, as they cannot see the Windows adapter.
#[path = "../../../../crates/kx-mod-keyboard/tests/keyboard/known.rs"]
mod known;

use crate::names::{all_read, off_pages};
use kx_module_api::HostOs;
use kx_module_api::ports::{ShortcutInfo, Shortcuts};
use kx_platform_windows::WinShortcuts;

/// Every shortcut the Windows table lists, with its steps.
fn windows() -> Vec<ShortcutInfo> {
    WinShortcuts.known()
}

#[test]
fn every_id_on_the_default_pages_has_a_windows_entry() {
    assert_eq!(off_pages(&windows()), Vec::<String>::new());
}

#[test]
fn every_id_and_key_name_reads_in_every_language() {
    all_read(&windows(), HostOs::Windows);
}

#[test]
fn the_keyboard_tests_copy_of_the_table_is_the_windows_table() {
    assert_eq!(known::all(), windows());
}
