//! The shortcuts agree with the macOS table as the Windows one does: every id on the default pages has a macOS entry,
//! every id and key name reads in English, French and Arabic, and a Windows product's name has macOS' own.

use crate::names::{all_read, off_pages, own_names};
use kx_module_api::HostOs;
use kx_module_api::ports::Shortcuts;
use kx_platform_macos::shortcuts::MacShortcuts;

#[test]
fn every_id_on_the_default_pages_has_a_macos_entry_and_reads_in_every_language() {
    let known = MacShortcuts::new().known();
    assert_eq!(off_pages(&known), Vec::<String>::new());
    all_read(&known, HostOs::MacOs);
    own_names(&known, HostOs::MacOs);
}
