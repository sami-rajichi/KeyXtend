//! After `dll::system_only`, a library named without a folder loads only from System32, also by the call a delay-load
//! makes, so a copy beside the program no longer does. It changes the whole process, so this binary holds one test.
#![cfg(windows)]
#![allow(
    unsafe_code,
    clippy::unwrap_used,
    reason = "loads and frees a library by name; a failed setup should fail the test"
)]

use kx_platform_windows::dll;
use std::env;
use std::path::PathBuf;
use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_FLAGS, LoadLibraryExA, LoadLibraryW};
use windows::core::{HSTRING, PCSTR};

/// A small System32 library, which the probe copies.
const SOURCE: &str = "version.dll";
/// The copy's name, which no folder Windows searches holds.
const PROBE: &str = "kx-dll-own-probe.dll";
/// The variable naming the Windows folder.
const SYSTEM_ROOT: &str = "SystemRoot";

/// True when library `name` loads by name alone; it is freed at once.
fn loads(name: &str) -> bool {
    // SAFETY: loads a library by name; only a copy of a System32 library or that library itself can match.
    let Ok(module) = (unsafe { LoadLibraryW(&HSTRING::from(name)) }) else {
        return false;
    };
    // SAFETY: frees the handle the load above returned, once.
    let _ = unsafe { FreeLibrary(module) };
    true
}

/// True when library `name` loads as Microsoft's delay-load helper loads one: `LoadLibraryExA` with no flags.
fn delay_loads(name: &str) -> bool {
    let text = std::ffi::CString::new(name).unwrap();
    let flags = LOAD_LIBRARY_FLAGS(0);
    // SAFETY: the text outlives the call; only a copy of a System32 library or that library itself can match.
    let Ok(module) = (unsafe { LoadLibraryExA(PCSTR(text.as_ptr().cast()), None, flags) }) else {
        return false;
    };
    // SAFETY: frees the handle the load above returned, once.
    let _ = unsafe { FreeLibrary(module) };
    true
}

#[test]
fn after_system_only_the_programs_own_folder_lends_no_library() {
    let system = PathBuf::from(env::var_os(SYSTEM_ROOT).unwrap()).join("System32");
    let own = env::current_exe().unwrap().parent().unwrap().join(PROBE);
    std::fs::copy(system.join(SOURCE), &own).unwrap();
    let before = loads(PROBE) && delay_loads(PROBE);
    dll::system_only().unwrap();
    let after = [loads(PROBE), delay_loads(PROBE)];
    let system_still = loads(SOURCE) && delay_loads(SOURCE);
    std::fs::remove_file(&own).unwrap();
    assert!(before, "the program's folder is searched before");
    assert_eq!(after, [false, false], "and not after, by either call");
    assert!(system_still, "System32 still is");
}
