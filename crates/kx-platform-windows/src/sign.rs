//! Full powers on each PC (ADR-0108, ADR-0115): the installer's helper makes a key and a certificate that signs only
//! programs, trusts it in the PC's own list, turns uiAccess on in a copy of the program, signs and checks the copy and
//! puts it in the program's place. The rules work over a `Pc`, so tests never touch the PC's stores; the calls are in
//! `win`.
#![cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "Only Windows signs; tests cover the rules everywhere."
    )
)]

pub mod table;
#[cfg(windows)]
pub mod win;

use crate::uiaccess::switch::{self, Refusal};
use std::ffi::OsString;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use table::{Codes, Table};

/// What the one switch asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Sign the program with full powers.
    Sign,
    /// Remove what any run added.
    Remove,
}

/// What a run needs of the PC; Windows' own is `win::Machine`, and tests give a stand-in. A run holds its key, its
/// certificate and its copy inside, and `undo` takes back what it added and did not finish.
pub trait Pc {
    /// Fails unless this process runs as an administrator.
    ///
    /// # Errors
    /// `Admin`.
    fn admin(&self) -> Result<(), Fault>;
    /// The real `folder`, links followed once, which must lie inside Program Files.
    ///
    /// # Errors
    /// `Folder`.
    fn protected(&self, folder: &Path) -> Result<PathBuf, Fault>;
    /// The program at `path`, refused while it runs.
    ///
    /// # Errors
    /// `Missing`, `InUse` or `Copy`.
    fn read(&mut self, path: &Path) -> Result<Vec<u8>, Fault>;
    /// Deletes the file at `path`; none there is no error.
    ///
    /// # Errors
    /// `Copy`.
    fn delete(&mut self, path: &Path) -> Result<(), Fault>;
    /// Takes every certificate of ours out of the trusted list.
    ///
    /// # Errors
    /// `Trust`.
    fn untrust_ours(&mut self) -> Result<(), Fault>;
    /// Makes the run's key and certificate.
    ///
    /// # Errors
    /// `Key`.
    fn make(&mut self) -> Result<(), Fault>;
    /// Adds the run's certificate to the trusted list.
    ///
    /// # Errors
    /// `Trust`.
    fn trust(&mut self) -> Result<(), Fault>;
    /// Writes `bytes` to a new file at `path` and holds it alone.
    ///
    /// # Errors
    /// `Copy`.
    fn copy(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Fault>;
    /// Signs the held copy with the run's key.
    ///
    /// # Errors
    /// `Sign`.
    fn sign(&mut self) -> Result<(), Fault>;
    /// Destroys the run's key.
    fn destroy(&mut self);
    /// Checks the held copy as Windows does, and that the run's certificate signed it.
    ///
    /// # Errors
    /// `Check`.
    fn check(&mut self) -> Result<(), Fault>;
    /// Writes the held copy through to the disk and moves it over the program at `path` in one step.
    ///
    /// # Errors
    /// `Copy`.
    fn place(&mut self, path: &Path) -> Result<(), Fault>;
    /// Takes back what this run added and did not finish: the held copy, the trusted certificate and the key.
    fn undo(&mut self);
}

/// What the switch in `args` asks: exactly one of the table's two words.
///
/// # Errors
/// `Usage` for none, two, or a word it does not know.
pub fn mode(args: &[OsString], t: &Table) -> Result<Mode, Fault> {
    match args {
        [one] if *one == *t.switch.sign => Ok(Mode::Sign),
        [one] if *one == *t.switch.remove => Ok(Mode::Remove),
        _ => Err(Fault::Usage),
    }
}

/// Runs the switch in `args` over the program in the helper's `folder`, as an administrator in Program Files alone.
///
/// # Errors
/// Why it stopped; whatever this run added is taken back.
pub fn run(pc: &mut impl Pc, folder: &Path, args: &[OsString], t: &Table) -> Result<(), Fault> {
    let mode = mode(args, t)?;
    pc.admin()?;
    let folder = pc.protected(folder)?;
    match mode {
        Mode::Sign => sign(pc, &folder, t),
        Mode::Remove => clear(pc, &folder, t),
    }
}

/// Signs the program in `folder` with full powers. A program the switch refuses changes nothing; otherwise what an
/// earlier run or a stop left goes first, and any later failure takes this run back, so the program stays as it was.
///
/// # Errors
/// Why it stopped.
pub fn sign(pc: &mut impl Pc, folder: &Path, t: &Table) -> Result<(), Fault> {
    let (program, copy) = (folder.join(&t.files.program), folder.join(&t.files.copy));
    let mut bytes = pc.read(&program)?;
    switch::turn_on(&mut bytes).map_err(Fault::Refused)?;
    clear(pc, folder, t)?;
    let done = steps(pc, &program, &copy, &bytes);
    if done.is_err() {
        pc.undo();
    }
    done
}

/// The run's own steps: the key and certificate, their trust, the copy, its signature, the key's end, the check and
/// the move.
fn steps(pc: &mut impl Pc, program: &Path, copy: &Path, bytes: &[u8]) -> Result<(), Fault> {
    pc.make()?;
    pc.trust()?;
    pc.copy(copy, bytes)?;
    let signed = pc.sign();
    pc.destroy();
    signed?;
    pc.check()?;
    pc.place(program)
}

/// Removes what any run added: a copy a stop left in `folder`, and every certificate of ours.
///
/// # Errors
/// Why it stopped.
pub fn clear(pc: &mut impl Pc, folder: &Path, t: &Table) -> Result<(), Fault> {
    pc.delete(&folder.join(&t.files.copy))?;
    pc.untrust_ours()
}

/// True when `folder` lies strictly inside one of `roots`, part by part and in any letter case, as Windows compares
/// names. A part that climbs back (`..`) is never inside.
#[must_use]
pub fn inside(folder: &Path, roots: &[impl AsRef<Path>]) -> bool {
    let parts = |p: &Path| -> Option<Vec<String>> {
        let each = p.components().map(|c| match c {
            Component::ParentDir => None,
            c => Some(c.as_os_str().to_string_lossy().to_lowercase()),
        });
        each.collect()
    };
    let Some(folder) = parts(folder) else {
        return false;
    };
    let within =
        |root: &Path| parts(root).is_some_and(|r| folder.len() > r.len() && folder.starts_with(&r));
    roots.iter().any(|r| within(r.as_ref()))
}

/// Why a run stopped, with Windows' code where it gave one. No variant names a path or a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// No switch, two, or one it does not know.
    Usage,
    /// It does not run as an administrator.
    Admin,
    /// Its folder is not in Program Files.
    Folder,
    /// No program beside it.
    Missing,
    /// The program runs.
    InUse,
    /// The program is not one the switch takes.
    Refused(Refusal),
    /// The key or the certificate was not made.
    Key(i32),
    /// The trusted list refused a change.
    Trust(i32),
    /// The copy was not written or put in place, or a file was not read.
    Copy(i32),
    /// The copy was not signed.
    Sign(i32),
    /// The signature did not check.
    Check(i32),
    /// An unexpected stop.
    Stop,
}

impl Fault {
    /// The code the helper ends with for this fault, from `codes`.
    #[must_use]
    pub const fn code(self, codes: &Codes) -> u8 {
        match self {
            Self::Usage => codes.usage,
            Self::Admin => codes.admin,
            Self::Folder => codes.folder,
            Self::Missing => codes.missing,
            Self::InUse => codes.in_use,
            Self::Refused(_) => codes.refused,
            Self::Key(_) => codes.key,
            Self::Trust(_) => codes.trust,
            Self::Copy(_) => codes.copy,
            Self::Sign(_) => codes.sign,
            Self::Check(_) => codes.check,
            Self::Stop => codes.stop,
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (what, code) = match self {
            Self::Usage => ("it takes one switch it knows", None),
            Self::Admin => ("it needs an administrator", None),
            Self::Folder => ("its folder is not in Program Files", None),
            Self::Missing => ("the program is not beside it", None),
            Self::InUse => ("the program is running", None),
            Self::Refused(why) => return write!(f, "the program was refused: {why}"),
            Self::Key(c) => ("the key or the certificate was not made", Some(c)),
            Self::Trust(c) => ("the trusted list refused a change", Some(c)),
            Self::Copy(c) => ("a file was not read, written or put in place", Some(c)),
            Self::Sign(c) => ("the copy was not signed", Some(c)),
            Self::Check(c) => ("the signature did not check", Some(c)),
            Self::Stop => ("it stopped unexpectedly", None),
        };
        match code {
            Some(c) => write!(f, "{what} (0x{c:08X})"),
            None => f.write_str(what),
        }
    }
}

impl std::error::Error for Fault {}

#[cfg(test)]
mod tests;
