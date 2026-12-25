//! Windows' own PC for a run: the machine's trusted list, the files beside the helper, and the key, certificate and
//! copy the run holds. Dropping it takes back what the run added and did not finish, also when a panic unwinds.

use super::super::table::Table;
use super::super::{Fault, Pc, inside};
use super::Signer;
use super::cert::Cert;
use super::held::{Held, read_program};
use super::seal;
use super::store::Store;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SHARING_VIOLATION, HANDLE, WIN32_ERROR,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::{
    FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::{Error, GUID};

/// No Windows code: a step taken out of order, which the rules never do.
const NONE: i32 = 0;

/// Windows' code of `e`.
fn code(e: &Error) -> i32 {
    e.code().0
}

/// The run on this PC. Its trusted list opens only when a step needs it, after the checks that need none.
#[derive(Debug)]
pub struct Machine {
    table: Table,
    store: Option<Store>,
    signer: Option<Signer>,
    cert: Option<Cert>,
    copy: Option<Held>,
    placed: bool,
}

impl Machine {
    /// The run over the PC's own trusted list.
    #[must_use]
    pub const fn new(table: Table) -> Self {
        Self::with(table, None)
    }

    /// The run over the list `store`, which tests keep in memory.
    #[must_use]
    pub const fn over(table: Table, store: Store) -> Self {
        Self::with(table, Some(store))
    }

    /// The run over `store`, or the PC's own list when none.
    const fn with(table: Table, store: Option<Store>) -> Self {
        Self {
            table,
            store,
            signer: None,
            cert: None,
            copy: None,
            placed: false,
        }
    }

    /// The list the run trusts in, for tests to look at.
    #[cfg(test)]
    pub(crate) const fn store(&self) -> Option<&Store> {
        self.store.as_ref()
    }

    /// The trusted list, opened at its first use: the PC's own needs an administrator.
    fn list(&mut self) -> Result<&Store, Fault> {
        if self.store.is_none() {
            self.store = Some(Store::machine().map_err(|e| Fault::Trust(code(&e)))?);
        }
        self.store.as_ref().ok_or(Fault::Trust(NONE))
    }

    /// The run's certificate, once made.
    pub(crate) fn cert(&self) -> Result<&Cert, Fault> {
        self.cert.as_ref().ok_or(Fault::Key(NONE))
    }
}

impl Pc for Machine {
    #[allow(
        unsafe_code,
        reason = "Reads this process's own token, then closes it."
    )]
    fn admin(&self) -> Result<(), Fault> {
        let mut token = HANDLE::default();
        let mut raised = TOKEN_ELEVATION::default();
        let (mut len, size) = (
            0u32,
            u32::try_from(size_of::<TOKEN_ELEVATION>()).unwrap_or_default(),
        );
        // SAFETY: the token is ours and closed below; `raised` holds `size` bytes.
        let read = unsafe {
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token)
                .map_err(|_| Fault::Admin)?;
            let to = Some((&raw mut raised).cast());
            let read = GetTokenInformation(token, TokenElevation, to, size, &raw mut len);
            let _ = windows::Win32::Foundation::CloseHandle(token);
            read
        };
        let raised = read.is_ok() && raised.TokenIsElevated != 0;
        if raised { Ok(()) } else { Err(Fault::Admin) }
    }

    fn protected(&self, folder: &Path) -> Result<PathBuf, Fault> {
        let real = |p: &Path| std::fs::canonicalize(p).ok();
        let roots: Vec<_> = [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86]
            .iter()
            .filter_map(known)
            .filter_map(|p| real(&p))
            .collect();
        let folder = real(folder).ok_or(Fault::Folder)?;
        if inside(&folder, &roots) {
            Ok(folder)
        } else {
            Err(Fault::Folder)
        }
    }

    fn read(&mut self, path: &Path) -> Result<Vec<u8>, Fault> {
        read_program(path, self.table.files.most_bytes).map_err(|e| match e.code() {
            c if c == ERROR_SHARING_VIOLATION.to_hresult() => Fault::InUse,
            c if [ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND]
                .map(WIN32_ERROR::to_hresult)
                .contains(&c) =>
            {
                Fault::Missing
            }
            c => Fault::Copy(c.0),
        })
    }

    fn delete(&mut self, path: &Path) -> Result<(), Fault> {
        match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Fault::Copy(code(&e.into()))),
            _ => Ok(()),
        }
    }

    fn untrust_ours(&mut self) -> Result<(), Fault> {
        let mark = self.table.certificate.clone();
        let gone = self.list()?.untrust_ours(&mark);
        gone.map(drop).map_err(|e| Fault::Trust(code(&e)))
    }

    fn make(&mut self) -> Result<(), Fault> {
        let signer = Signer::new(&self.table).map_err(|e| Fault::Key(code(&e)))?;
        self.cert = Some(signer.cert().dup().map_err(|e| Fault::Key(code(&e)))?);
        self.signer = Some(signer);
        Ok(())
    }

    fn trust(&mut self) -> Result<(), Fault> {
        self.list()?;
        let (Some(store), Some(cert)) = (&self.store, &self.cert) else {
            return Err(Fault::Trust(NONE));
        };
        let added = store.trust(cert, &self.table.certificate);
        added.map_err(|e| Fault::Trust(code(&e)))
    }

    fn copy(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Fault> {
        self.copy = Some(Held::write(path, bytes).map_err(|e| Fault::Copy(code(&e)))?);
        Ok(())
    }

    fn sign(&mut self) -> Result<(), Fault> {
        let (copy, cert) = (self.copy.as_ref().ok_or(Fault::Sign(NONE))?, self.cert()?);
        seal::sign(copy, cert).map_err(|e| Fault::Sign(code(&e)))
    }

    fn destroy(&mut self) {
        self.signer = None;
    }

    fn check(&mut self) -> Result<(), Fault> {
        let (copy, cert) = (self.copy.as_ref().ok_or(Fault::Check(NONE))?, self.cert()?);
        seal::check(copy, cert).map_err(|e| Fault::Check(code(&e)))
    }

    fn place(&mut self, path: &Path) -> Result<(), Fault> {
        let copy = self.copy.take().ok_or(Fault::Copy(NONE))?;
        copy.place(path).map_err(|e| Fault::Copy(code(&e)))?;
        self.placed = true;
        Ok(())
    }

    fn undo(&mut self) {
        self.signer = None;
        self.copy = None;
        if self.placed {
            return;
        }
        // By its exact bytes, so a certificate whose mark failed goes too; one not there is no error.
        if let (Some(store), Some(cert)) = (&self.store, &self.cert)
            && store.untrust(cert).is_ok()
        {
            self.cert = None;
        }
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        self.undo();
    }
}

/// The known folder `id`, as Windows names it.
#[allow(
    unsafe_code,
    reason = "Asks a known folder's path, then frees its text."
)]
fn known(id: &GUID) -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    // SAFETY: a plain query with a known-folder id; Windows allocates the text it returns.
    let p = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.ok()?;
    // SAFETY: `p` is the text Windows just returned, still unfreed.
    let path = std::ffi::OsString::from_wide(unsafe { p.as_wide() });
    // SAFETY: frees the text Windows allocated, once; `path` is a copy.
    unsafe { CoTaskMemFree(Some(p.0.cast_const().cast())) };
    Some(path.into())
}
