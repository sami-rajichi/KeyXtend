//! The keychain side of the key guard, on the desk's one worker. The keychain may not ask the user anything from this
//! process, so a locked one is an error, never a prompt.
#![allow(
    unsafe_code,
    reason = "The keychain has no binding here; each call says why it is sound."
)]

use super::{SHIPPED, Table};
use kx_crypto::{GuardError, KeyGuard, Zeroizing};
use kx_platform_unix::keyguard::{Desk, Fault, WrapKey, new_wrap_key, opened, sealed, wrap_key};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::slice;
use std::sync::LazyLock;

/// The keychain's status for a call that worked.
const DONE: i32 = 0;

// SecKeychain.h and SecKeychainItem.h. Apple calls them deprecated in favour of `SecItem`, which reaches the same login
// keychain but offers no way to keep every prompt off.
#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn SecKeychainSetUserInteractionAllowed(state: u8) -> i32;
    fn SecKeychainFindGenericPassword(
        keychain: *const c_void,
        service_len: u32,
        service: *const u8,
        account_len: u32,
        account: *const u8,
        len: *mut u32,
        data: *mut *mut c_void,
        item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainAddGenericPassword(
        keychain: *const c_void,
        service_len: u32,
        service: *const u8,
        account_len: u32,
        account: *const u8,
        len: u32,
        data: *const c_void,
        item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainItemFreeContent(attributes: *mut c_void, data: *mut c_void) -> i32;
}

/// The one worker for the run, its prompts off before the first call; a thread that cannot start leaves the guard
/// unavailable.
static DESK: LazyLock<Option<Desk<()>>> = LazyLock::new(|| {
    // SAFETY: it takes a plain `Boolean` and turns this process's keychain prompts off.
    let quiet = unsafe { SecKeychainSetUserInteractionAllowed(0) };
    let table = SHIPPED.as_ref().filter(|_| quiet == DONE)?;
    Desk::start(table.wait(), table.rest()).ok()
});

/// The key guard on macOS: a wrap key kept in the user's login keychain, which never shows a prompt.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacKeyGuard;

impl KeyGuard for MacKeyGuard {
    fn wrap(&self, key: &[u8]) -> Result<Vec<u8>, GuardError> {
        let (table, desk) = parts()?;
        let wrap = desk.ask(move |()| kept_or_made(table))?;
        sealed(&wrap, table.aad.as_bytes(), key)
    }

    fn unwrap(&self, wrapped: &[u8]) -> Result<Zeroizing<Vec<u8>>, GuardError> {
        let (table, desk) = parts()?;
        let wrap = desk.ask(move |()| kept(table))?;
        opened(&[wrap], table.aad.as_bytes(), wrapped)
    }
}

/// The shipped table and the worker, when both are there.
fn parts() -> Result<(&'static Table, &'static Desk<()>), GuardError> {
    let table = SHIPPED.as_ref().ok_or(GuardError::Unavailable)?;
    let desk = DESK.as_ref().ok_or(GuardError::Unavailable)?;
    Ok((table, desk))
}

/// The wrap key kept for us, or a new one, made and kept; the one worker never makes two.
fn kept_or_made(t: &Table) -> Result<WrapKey, Fault> {
    match kept(t) {
        Err(Fault::NoItem) => made(t),
        other => other,
    }
}

/// `text` as the keychain's calls take it: its bytes and how many there are.
fn named(text: &str) -> Result<(u32, *const u8), Fault> {
    let len = u32::try_from(text.len()).map_err(|_| Fault::Other)?;
    Ok((len, text.as_ptr()))
}

/// The wrap key the keychain keeps for us.
fn kept(t: &Table) -> Result<WrapKey, Fault> {
    let (service, account) = (named(&t.service)?, named(&t.account)?);
    let (mut len, mut data) = (0, null_mut());
    // SAFETY: each name is a live slice with its own length, the out pointers are live locals, and no item is asked for.
    let code = unsafe {
        SecKeychainFindGenericPassword(
            null(),
            service.0,
            service.1,
            account.0,
            account.1,
            &raw mut len,
            &raw mut data,
            null_mut(),
        )
    };
    done(t, code)?;
    if data.is_null() {
        return Err(Fault::Other);
    }
    let found = usize::try_from(len).map_err(|_| Fault::Other);
    // SAFETY: the keychain gave `len` readable bytes at `data`, which live until they are freed below.
    let key = found.map(|len| wrap_key(unsafe { slice::from_raw_parts(data.cast(), len) }));
    // SAFETY: `data` came from the find above, is freed once, and nothing reads it after.
    unsafe { SecKeychainItemFreeContent(null_mut(), data) };
    key?.ok_or(Fault::Other)
}

/// A new wrap key, kept in the login keychain, readable by this program alone.
fn made(t: &Table) -> Result<WrapKey, Fault> {
    let key = new_wrap_key()?;
    let (service, account) = (named(&t.service)?, named(&t.account)?);
    let len = u32::try_from(key.len()).map_err(|_| Fault::Other)?;
    // SAFETY: each name and the key are live slices with their own lengths, and no item is asked for.
    let code = unsafe {
        SecKeychainAddGenericPassword(
            null(),
            service.0,
            service.1,
            account.0,
            account.1,
            len,
            key.as_ptr().cast(),
            null_mut(),
        )
    };
    done(t, code)?;
    Ok(key)
}

/// What status `code` means.
fn done(t: &Table, code: i32) -> Result<(), Fault> {
    let c = &t.codes;
    if code == DONE {
        return Ok(());
    }
    tracing::debug!(code, "the keychain refused a call");
    Err(match code {
        _ if code == c.no_item => Fault::NoItem,
        _ if code == c.no_service => Fault::NoService,
        _ if code == c.no_keychain => Fault::NoCollection,
        _ if c.locked.contains(&code) => Fault::Locked,
        _ => Fault::Other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// The shipped table under an item name of the test's own, so no real key is ever touched.
    fn own(name: &str) -> Table {
        let mut t = SHIPPED.clone().unwrap();
        t.service = format!("KeyXtend test {name} {}", std::process::id());
        t
    }

    /// Deletes the test's item when the test ends.
    struct Item(Table);

    impl Drop for Item {
        fn drop(&mut self) {
            let names = ["-s", &self.0.service, "-a", &self.0.account];
            let _ = Command::new("/usr/bin/security")
                .arg("delete-generic-password")
                .args(names)
                .output();
        }
    }

    #[test]
    fn a_key_is_made_once_and_kept_in_the_login_keychain() {
        assert!(DESK.is_some(), "the prompts are off");
        let item = Item(own("kept"));
        assert_eq!(kept(&item.0).err(), Some(Fault::NoItem));
        let first = kept_or_made(&item.0).unwrap();
        assert_eq!(**kept_or_made(&item.0).unwrap(), **first, "the same key");
        assert_eq!(**kept(&item.0).unwrap(), **first);
    }

    #[test]
    fn each_known_code_reads_as_its_fault() {
        let t = SHIPPED.as_ref().unwrap();
        assert_eq!(done(t, DONE), Ok(()));
        assert_eq!(done(t, t.codes.no_item), Err(Fault::NoItem));
        assert_eq!(done(t, t.codes.locked[0]), Err(Fault::Locked));
        assert_eq!(done(t, -1), Err(Fault::Other));
    }
}
