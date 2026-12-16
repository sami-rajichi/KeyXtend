//! The shortcuts agree with the Linux table as the Windows one does: every id on the default pages has a Linux entry
//! where the desktop has the shortcut, every id has its name in English, French and Arabic, a name that is a Windows
//! product has Linux's own, and every key name Linux sends reads in all three.

use crate::names::{all_read, off_pages, own_names};
use kx_module_api::HostOs;
use kx_module_api::ports::{ShortcutInfo, Shortcuts};
use kx_platform_linux::Desktop;
use kx_platform_linux::shortcuts::LinuxShortcuts;

/// The desktops the table names.
const DESKTOPS: [Desktop; 3] = [Desktop::Gnome, Desktop::Kde, Desktop::Other];

/// The default-page id GNOME binds no key to, so its list leaves it out.
const GNOME_LACKS: &str = "show-desktop";
/// The id GNOME offers only where its system monitor is installed.
const GNOME_MAY_LACK: &str = "task-manager";

/// Every shortcut `desktop` has, with its steps.
fn linux(desktop: Desktop) -> Vec<ShortcutInfo> {
    LinuxShortcuts::new(desktop).known()
}

#[test]
fn every_id_on_the_default_pages_has_a_linux_entry_where_the_desktop_has_it() {
    assert_eq!(off_pages(&linux(Desktop::Kde)), Vec::<String>::new());
    let mut lacking = off_pages(&linux(Desktop::Gnome));
    lacking.retain(|id| id != GNOME_MAY_LACK);
    assert_eq!(lacking, [GNOME_LACKS]);
}

#[test]
fn every_id_and_key_name_reads_in_every_language() {
    for desktop in DESKTOPS {
        all_read(&linux(desktop), HostOs::Linux);
    }
}

#[test]
fn a_windows_product_name_has_linuxs_own_in_every_language() {
    for desktop in DESKTOPS {
        own_names(&linux(desktop), HostOs::Linux);
    }
}
