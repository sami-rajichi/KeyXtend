//! Why a stage, or the build folder an install copies, was refused: its own enum, so `DevError` stays the tools' list.

mod texts;

use std::fmt;

use crate::devtools::DevError;
use crate::devtools::uiaccess::switch::Refusal;
use crate::licences::LicenceError;

/// Why the stage check, or the install's look at its build folder, refused it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StageError {
    /// The folder lacks the program where this system's table puts it.
    NoExe(String),
    /// A staged file lies in a folder the stage must never hold.
    Banned(String),
    /// A staged file is QML or script source.
    Source(String),
    /// A staged file needs a library its loader finds neither in the stage nor among the system's libraries.
    Unresolved {
        /// The staged file, relative to the stage.
        by: String,
        /// The library it names.
        lib: String,
    },
    /// A library in the libraries' folder that nothing staged imports.
    Unused(String),
    /// A staged file that is not in the stage's list.
    Unplanned(String),
    /// A file that is not a readable Windows program or library.
    BadPe(String),
    /// A file that is not a readable 64-bit ELF program or library.
    BadElf(String),
    /// A staged ELF file searches a folder that does not start at its own folder or leaves the stage.
    RunPath {
        /// The staged file, relative to the stage.
        by: String,
        /// The folder it names.
        path: String,
    },
    /// A staged ELF file asks for a version that the oldest Linux the stage must start on does not offer programs.
    TooNew {
        /// The staged file, relative to the stage.
        by: String,
        /// The version it asks for, with its family.
        version: String,
        /// The name of that Linux.
        base: String,
    },
    /// A library of the building system's is not the file that was reviewed.
    NotReviewed {
        /// The staged file, relative to the stage.
        by: String,
        /// The SHA-256 it has.
        got: String,
    },
    /// A staged file the network rule does not list imports Qt's network library.
    NetworkImport {
        /// The staged file, relative to the stage.
        by: String,
        /// The network library it names.
        lib: String,
    },
    /// The program holds the gate-only build's flag, so it would act on another program's input.
    GateFlag {
        /// The program, relative to the stage.
        exe: String,
        /// The flag it holds.
        flag: String,
    },
    /// A staged file names a folder or the user of the PC that built it.
    Leak {
        /// The staged file, relative to the stage.
        by: String,
        /// The word for what it names.
        word: String,
        /// The text it holds.
        text: String,
    },
    /// The app's program asks for uiAccess already, or cannot be switched to ask for it.
    UiAccess {
        /// The program's file name.
        exe: String,
        /// What is wrong with it.
        why: Refusal,
    },
    /// The worker's program is not beside the app's.
    NoWorker(String),
    /// The worker's manifest asks for uiAccess.
    WorkerUiAccess(String),
    /// The setup helper's program is not beside the app's.
    NoSetup(String),
    /// The helper's manifest asks for no administrator, or for uiAccess.
    SetupLevel(String),
    /// The helper imports at start a library Windows may look for beside it.
    SetupImport {
        /// The helper's file name.
        exe: String,
        /// The library it names.
        lib: String,
    },
    /// The stage lacks the speech engine's processor part that every machine runs.
    NoFloor(String),
    /// A staged file other than the graphics-card part imports the graphics driver.
    DriverImport {
        /// The staged file, relative to the stage.
        by: String,
        /// The driver library it names.
        lib: String,
    },
    /// This Visual Studio folder holds no Visual C++ runtime to ship.
    NoRuntime(String),
    /// A notice is missing or empty, or this staged file has none.
    NoNotice(String),
    /// The notices could not be gathered.
    Notices(LicenceError),
    /// The voice folder lacks a file the platform names, or a notice.
    NoVoice(String),
    /// The packs folder lacks its index, a pack the index lists, or a credit file.
    NoWords(String),
    /// The pack index is empty or does not read.
    BadIndex(String),
    /// The stage's download, its files deflated, is over the budget.
    OverBudget {
        /// Its deflated size in MB.
        mb: u64,
        /// The budget in MB.
        max: u64,
    },
    /// A stage that mirrors Qt's layout puts a Qt folder where Qt does not keep it.
    NotMirrored {
        /// The stage's folder.
        ours: String,
        /// Qt's own folder.
        qt: String,
    },
    /// `QMAKE` names a Qt other than the reviewed one.
    QtVersion {
        /// The version qmake reports.
        found: String,
        /// The reviewed version.
        want: String,
    },
    /// The system xtask runs on has no stage table.
    NoTable,
}

impl From<StageError> for DevError {
    fn from(err: StageError) -> Self {
        Self::Stage(err)
    }
}

impl From<LicenceError> for DevError {
    fn from(err: LicenceError) -> Self {
        Self::Stage(StageError::Notices(err))
    }
}

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Banned(path) => write!(f, "{path} is a network, TLS or debug plugin; none ship"),
            Self::Unplanned(path) => write!(
                f,
                "{path} is not in the stage's list; only listed files ship"
            ),
            Self::OverBudget { mb, max } => {
                write!(f, "{mb} MB deflated is over the {max} MB download budget")
            }
            Self::Unresolved { .. }
            | Self::Unused(_)
            | Self::NetworkImport { .. }
            | Self::RunPath { .. }
            | Self::TooNew { .. } => self.fmt_walk(f),
            Self::NoExe(_)
            | Self::NoWorker(_)
            | Self::WorkerUiAccess(_)
            | Self::NoSetup(_)
            | Self::SetupLevel(_)
            | Self::SetupImport { .. } => self.fmt_programs(f),
            Self::NoFloor(_)
            | Self::DriverImport { .. }
            | Self::NoRuntime(_)
            | Self::NoNotice(_)
            | Self::Notices(_)
            | Self::NotReviewed { .. }
            | Self::NoVoice(_)
            | Self::NoWords(_)
            | Self::BadIndex(_) => self.fmt_beside(f),
            Self::Source(_)
            | Self::GateFlag { .. }
            | Self::Leak { .. }
            | Self::UiAccess { .. }
            | Self::BadPe(_)
            | Self::BadElf(_)
            | Self::NotMirrored { .. }
            | Self::QtVersion { .. }
            | Self::NoTable => self.fmt_read(f),
        }
    }
}

impl StageError {
    /// The texts of the refusals about what a staged file is and how it reads, which Qt and table the stage takes, and
    /// where Qt's folders sit.
    fn fmt_read(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(path) => write!(
                f,
                "{path} is QML or script source; ours is compiled into the program"
            ),
            Self::GateFlag { exe, flag } => {
                write!(
                    f,
                    "{exe} holds {flag}: a gate-only build, which never ships"
                )
            }
            Self::Leak { by, word, text } => {
                write!(f, "{by} names the building PC's {word}: {text}")
            }
            Self::UiAccess { exe, why } => write!(f, "{exe} cannot get uiAccess: {why}"),
            Self::BadPe(path) => write!(f, "{path} is not a readable Windows program or library"),
            Self::BadElf(path) => {
                write!(f, "{path} is not a readable 64-bit ELF program or library")
            }
            Self::QtVersion { found, want } => {
                write!(f, "qmake reports Qt {found}; only Qt {want} is reviewed")
            }
            Self::NoTable => write!(f, "no stage table for this system"),
            Self::NotMirrored { ours, qt } => {
                write!(
                    f,
                    "the stage's {ours} is not where Qt keeps {qt}, so Qt would not find it"
                )
            }
            // `fmt` sends only the refusals above here; any other still reads as its name, never as nothing.
            other => write!(f, "{other:?}"),
        }
    }

    /// The texts of the refusals about what ships beside the program: the engine, voice files, packs and notices.
    fn fmt_beside(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFloor(lib) => {
                write!(f, "{lib} is missing; every processor runs the engine on it")
            }
            Self::DriverImport { by, lib } => {
                write!(f, "{by} imports {lib}; only the graphics-card part may")
            }
            Self::NoRuntime(path) => {
                write!(
                    f,
                    "no Visual C++ runtime under {path}; install Visual Studio's C++ tools"
                )
            }
            Self::NoNotice(path) => {
                write!(f, "{path} has no licence notice, or is one and empty")
            }
            Self::Notices(why) => write!(f, "{why}"),
            Self::NotReviewed { by, got } => {
                write!(
                    f,
                    "{by} is not the reviewed file (SHA-256 {got}); review it, then update the table and THIRD_PARTY.md"
                )
            }
            Self::NoVoice(path) => {
                write!(
                    f,
                    "{path} is missing; the voice files ship beside the worker"
                )
            }
            Self::NoWords(path) => {
                write!(
                    f,
                    "{path} is missing; the packs ship with their index and credits"
                )
            }
            Self::BadIndex(path) => write!(f, "{path} is empty or not a pack index"),
            // `fmt` sends only the refusals above here; any other still reads as its name, never as nothing.
            other => write!(f, "{other:?}"),
        }
    }
}

#[cfg(test)]
mod tests;
