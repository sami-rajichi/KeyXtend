//! A PC in memory for the run's rules: its files, its trusted certificates of ours by number, and what one run holds.

use super::super::{Fault, Pc};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The steps a stand-in hears, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Read,
    Delete,
    UntrustOurs,
    Make,
    Trust,
    Copy,
    Sign,
    Destroy,
    Check,
    Place,
    Undo,
}

/// The run's steps, in order, when all goes well.
pub const ALL: [Step; 10] = [
    Step::Read,
    Step::Delete,
    Step::UntrustOurs,
    Step::Make,
    Step::Trust,
    Step::Copy,
    Step::Sign,
    Step::Destroy,
    Step::Check,
    Step::Place,
];
/// A made-up Windows code for a refusal.
pub const NO: i32 = -7;

/// A PC in memory: its files, its trusted certificates of ours by number, and what one run holds.
#[derive(Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "The stand-in's switches, one for each case."
)]
pub struct Standin {
    pub files: BTreeMap<PathBuf, Vec<u8>>,
    pub running: bool,
    pub user: bool,
    pub elsewhere: bool,
    /// The folder as it really is, when a link leads elsewhere.
    pub real: Option<PathBuf>,
    pub trusted: Vec<u32>,
    pub made: u32,
    pub key: bool,
    pub held: Option<Vec<u8>>,
    pub placed: bool,
    pub fail: Option<Step>,
    pub heard: Vec<Step>,
}

impl Standin {
    /// Hears `step`, failing it with `fault` when the test asks.
    fn hear(&mut self, step: Step, fault: Fault) -> Result<(), Fault> {
        self.heard.push(step);
        if self.fail == Some(step) {
            Err(fault)
        } else {
            Ok(())
        }
    }

    /// What the run's signature adds to the copy.
    pub fn seal(n: u32) -> Vec<u8> {
        format!("signed by {n}").into_bytes()
    }
}

impl Pc for Standin {
    fn admin(&self) -> Result<(), Fault> {
        if self.user { Err(Fault::Admin) } else { Ok(()) }
    }

    fn protected(&self, folder: &Path) -> Result<PathBuf, Fault> {
        if self.elsewhere {
            return Err(Fault::Folder);
        }
        Ok(self.real.clone().unwrap_or_else(|| folder.to_path_buf()))
    }

    fn read(&mut self, path: &Path) -> Result<Vec<u8>, Fault> {
        self.hear(Step::Read, Fault::Copy(NO))?;
        if self.running {
            return Err(Fault::InUse);
        }
        self.files.get(path).cloned().ok_or(Fault::Missing)
    }

    fn delete(&mut self, path: &Path) -> Result<(), Fault> {
        self.hear(Step::Delete, Fault::Copy(NO))?;
        self.files.remove(path);
        Ok(())
    }

    fn untrust_ours(&mut self) -> Result<(), Fault> {
        self.hear(Step::UntrustOurs, Fault::Trust(NO))?;
        self.trusted.clear();
        Ok(())
    }

    fn make(&mut self) -> Result<(), Fault> {
        self.hear(Step::Make, Fault::Key(NO))?;
        (self.made, self.key, self.placed) = (self.made + 1, true, false);
        Ok(())
    }

    fn trust(&mut self) -> Result<(), Fault> {
        self.hear(Step::Trust, Fault::Trust(NO))?;
        self.trusted.push(self.made);
        Ok(())
    }

    fn copy(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Fault> {
        self.hear(Step::Copy, Fault::Copy(NO))?;
        assert!(
            !self.files.contains_key(path),
            "no copy is left before one is made"
        );
        self.held = Some(bytes.to_vec());
        Ok(())
    }

    fn sign(&mut self) -> Result<(), Fault> {
        self.hear(Step::Sign, Fault::Sign(NO))?;
        assert!(self.key, "a live key signs");
        let held = self.held.as_mut().ok_or(Fault::Sign(NO))?;
        held.extend(Self::seal(self.made));
        Ok(())
    }

    fn destroy(&mut self) {
        self.heard.push(Step::Destroy);
        self.key = false;
    }

    fn check(&mut self) -> Result<(), Fault> {
        self.hear(Step::Check, Fault::Check(NO))?;
        let signed = self
            .held
            .as_ref()
            .is_some_and(|h| h.ends_with(&Self::seal(self.made)));
        let trusted = self.trusted.contains(&self.made);
        (signed && trusted).then_some(()).ok_or(Fault::Check(NO))
    }

    fn place(&mut self, path: &Path) -> Result<(), Fault> {
        self.hear(Step::Place, Fault::Copy(NO))?;
        let held = self.held.take().ok_or(Fault::Copy(NO))?;
        self.files.insert(path.to_path_buf(), held);
        self.placed = true;
        Ok(())
    }

    fn undo(&mut self) {
        self.heard.push(Step::Undo);
        self.held = None;
        if !self.placed {
            self.trusted.retain(|n| *n != self.made);
        }
        self.key = false;
    }
}
