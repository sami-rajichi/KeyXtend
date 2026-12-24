//! The registry calls of the start at sign-in: one value read from either hive, and the person's own written or
//! deleted.

use super::{Hive, Store, WinSignIn};
use kx_platform::ui::UiError;
use std::ffi::c_void;
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS,
    ERROR_UNSUPPORTED_TYPE, WIN32_ERROR,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, REG_SZ, RRF_RT_REG_BINARY,
    RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::HSTRING;

/// The registry of this PC.
#[derive(Clone, Copy, Debug, Default)]
pub struct Registry;

impl WinSignIn<Registry> {
    /// The start at sign-in of the program that runs now.
    #[must_use]
    pub fn current() -> Self {
        Self::new(Registry, std::env::current_exe().ok())
    }
}

impl Hive {
    /// Its root key.
    const fn root(self) -> HKEY {
        match self {
            Self::Machine => HKEY_LOCAL_MACHINE,
            Self::User => HKEY_CURRENT_USER,
        }
    }
}

/// `code` as an answer: success, or Windows' refusal.
fn done(code: WIN32_ERROR) -> Result<(), UiError> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(UiError::Refused(code.to_hresult().0))
    }
}

/// True when `code` says the value or its key is not there.
fn missing(code: WIN32_ERROR) -> bool {
    [ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND].contains(&code)
}

/// What Windows `got`: none when no value of the asked type is there, and any other code as its refusal.
fn found<T>(got: Result<T, WIN32_ERROR>) -> Result<Option<T>, UiError> {
    match got {
        Ok(got) => Ok(Some(got)),
        Err(e) if missing(e) || e == ERROR_UNSUPPORTED_TYPE => Ok(None),
        Err(e) => Err(UiError::Refused(e.to_hresult().0)),
    }
}

/// Fills `size` bytes at `to` with the value `name` of `key` under `hive` when its type is `kind`, or only asks its
/// size with no `to`: how many bytes it takes, or Windows' code.
///
/// # Safety
/// `to` must be valid for writes of `size` bytes.
#[allow(unsafe_code, reason = "Reads one registry value into a live buffer.")]
unsafe fn fill(
    (hive, key, name): (Hive, &str, &str),
    kind: REG_ROUTINE_FLAGS,
    to: Option<*mut c_void>,
    mut size: u32,
) -> Result<u32, WIN32_ERROR> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let told = Some(&raw mut size);
    // SAFETY: the caller's buffer holds `size` bytes; Windows writes at most those, and the size back.
    let code = unsafe { RegGetValueW(hive.root(), &key, &name, kind, None, to, told) };
    if code == ERROR_SUCCESS {
        Ok(size)
    } else {
        Err(code)
    }
}

/// A buffer's `len` items of `T` in bytes; a table's small number always fits.
fn bytes_of<T>(len: usize) -> u32 {
    u32::try_from(len.saturating_mul(size_of::<T>())).unwrap_or(u32::MAX)
}

impl Store for Registry {
    #[allow(unsafe_code, reason = "Reads one registry text into a live buffer.")]
    fn text(
        &self,
        hive: Hive,
        key: &str,
        name: &str,
        units: usize,
    ) -> Result<Option<String>, UiError> {
        let mut buf = vec![0_u16; units];
        let size = bytes_of::<u16>(buf.len());
        let to = buf.as_mut_ptr().cast();
        // SAFETY: `buf` lives past the call and holds `size` bytes.
        let got = unsafe { fill((hive, key, name), RRF_RT_REG_SZ, Some(to), size) };
        if got == Err(ERROR_MORE_DATA) {
            return Ok(None);
        }
        Ok(found(got)?.and_then(|_| {
            let end = buf.iter().position(|&u| u == 0).unwrap_or(buf.len());
            String::from_utf16(&buf[..end]).ok()
        }))
    }

    #[allow(
        unsafe_code,
        reason = "Asks the size of a registry value, then reads it into a live buffer."
    )]
    fn first(&self, hive: Hive, key: &str, name: &str, most: usize) -> Result<Option<u8>, UiError> {
        let at = (hive, key, name);
        // SAFETY: there is no buffer to write.
        let Some(size) = found(unsafe { fill(at, RRF_RT_REG_BINARY, None, 0) })? else {
            return Ok(None);
        };
        if size > bytes_of::<u8>(most) {
            return Err(UiError::Refused(ERROR_MORE_DATA.to_hresult().0));
        }
        let mut buf = vec![0_u8; usize::try_from(size).unwrap_or_default()];
        let to = Some(buf.as_mut_ptr().cast());
        // SAFETY: `buf` lives past the call and holds `size` bytes.
        let got = found(unsafe { fill(at, RRF_RT_REG_BINARY, to, size) })?;
        Ok(got.and_then(|size| buf.first().copied().filter(|_| size > 0)))
    }

    #[allow(unsafe_code, reason = "Writes one registry text of the person's own.")]
    fn set(&self, key: &str, name: &str, text: &str) -> Result<(), UiError> {
        let (key, name, text) = (HSTRING::from(key), HSTRING::from(name), crate::wide(text));
        let size = bytes_of::<u16>(text.len());
        let data = Some(text.as_ptr().cast());
        // SAFETY: `text` ends with a null, holds `size` bytes and lives past the call.
        done(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key, &name, REG_SZ.0, data, size) })
    }

    #[allow(
        unsafe_code,
        reason = "Deletes one registry value of the person's own."
    )]
    fn delete(&self, key: &str, name: &str) -> Result<(), UiError> {
        let (key, name) = (HSTRING::from(key), HSTRING::from(name));
        // SAFETY: both names end with a null and live past the call.
        let code = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &name) };
        if missing(code) { Ok(()) } else { done(code) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signin::entry::TABLE;

    /// A key of ours that is not there; nothing here writes the registry.
    const NONE: &str = r"Software\KeyXtend\none";

    #[test]
    fn a_value_that_is_not_there_reads_as_none_in_both_hives() {
        for hive in Hive::ALL {
            assert_eq!(Registry.text(hive, NONE, "x", 8), Ok(None));
            assert_eq!(Registry.first(hive, NONE, "x", 8), Ok(None));
        }
        assert_eq!(Registry.delete(NONE, "x"), Ok(()), "nothing to delete");
    }

    /// Reads a text every Windows holds, through the same calls as the entry.
    #[test]
    fn a_text_reads_whole_and_one_past_the_limit_reads_as_none() {
        let key = r"SOFTWARE\Microsoft\Windows\CurrentVersion";
        let read = |units| Registry.text(Hive::Machine, key, "ProgramFilesDir", units);
        let held = read(260)
            .unwrap()
            .expect("Windows names its programs folder");
        assert_eq!(Some(held), std::env::var("ProgramW6432").ok());
        assert_eq!(read(2), Ok(None));
    }

    /// Reads a value of 16 bytes every Windows holds, longer than a mark, and a text in a mark's place.
    #[test]
    fn a_longer_mark_reads_and_another_type_is_no_mark() {
        let zone = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";
        let long = Registry.first(Hive::Machine, zone, "StandardStart", 16);
        assert!(matches!(long, Ok(Some(_))), "{long:?}");
        let past = Registry.first(Hive::Machine, zone, "StandardStart", 15);
        assert!(past.is_err(), "past the limit: {past:?}");
        let key = r"SOFTWARE\Microsoft\Windows\CurrentVersion";
        let text = Registry.first(Hive::Machine, key, "ProgramFilesDir", 16);
        assert_eq!(text, Ok(None));
    }

    #[test]
    fn both_keys_open_for_reading_on_this_pc() {
        let t = TABLE.as_ref().expect("the table reads");
        for hive in Hive::ALL {
            let entry = Registry.text(hive, &t.keys.run, "KeyXtend no such entry", 8);
            let mark = Registry.first(hive, &t.keys.marks, "KeyXtend no such entry", 8);
            assert_eq!((entry, mark), (Ok(None), Ok(None)));
        }
    }
}
