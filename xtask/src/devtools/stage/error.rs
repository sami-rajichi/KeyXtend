//! Why a stage, or the build folder an install copies, was refused: its own enum, so `DevError` stays the tools' list.

use std::fmt;

use crate::devtools::DevError;

/// Why the stage check, or the install's look at its build folder, refused it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StageError {
    /// The folder lacks the program where this system's table puts it.
    NoExe(String),
    /// A staged file lies in a folder the stage must never hold.
    Banned(String),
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
    /// The worker's program is not beside the app's.
    NoWorker(String),
    /// The worker's manifest asks for uiAccess.
    WorkerUiAccess(String),
    /// The stage lacks the speech engine's processor part that every machine runs.
    NoFloor(String),
    /// A staged file other than the graphics-card part imports the graphics driver.
    DriverImport {
        /// The staged file, relative to the stage.
        by: String,
        /// The driver library it names.
        lib: String,
    },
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

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoExe(path) => write!(
                f,
                "no program in {path} where this system's table puts it; pick the build output"
            ),
            Self::Banned(path) => write!(f, "{path} is a network, TLS or debug plugin; none ship"),
            Self::Unplanned(path) => write!(
                f,
                "{path} is not in the stage's list; only listed files ship"
            ),
            Self::GateFlag { exe, flag } => {
                write!(
                    f,
                    "{exe} holds {flag}: a gate-only build, which never ships"
                )
            }
            Self::OverBudget { mb, max } => {
                write!(f, "{mb} MB deflated is over the {max} MB download budget")
            }
            Self::Unresolved { .. }
            | Self::Unused(_)
            | Self::NetworkImport { .. }
            | Self::RunPath { .. } => self.fmt_walk(f),
            Self::NoWorker(_)
            | Self::WorkerUiAccess(_)
            | Self::NoFloor(_)
            | Self::DriverImport { .. }
            | Self::NoVoice(_)
            | Self::NoWords(_)
            | Self::BadIndex(_) => self.fmt_beside(f),
            Self::BadPe(_)
            | Self::BadElf(_)
            | Self::NotMirrored { .. }
            | Self::QtVersion { .. }
            | Self::NoTable => self.fmt_read(f),
        }
    }
}

impl StageError {
    /// The texts of the import walk's refusals: what a staged file needs, imports and searches.
    fn fmt_walk(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unresolved { by, lib } => {
                write!(
                    f,
                    "{by} needs {lib}: not staged where it looks, not a system library"
                )
            }
            Self::Unused(lib) => write!(f, "{lib} is staged but nothing staged imports it"),
            Self::NetworkImport { by, lib } => {
                write!(
                    f,
                    "{by} imports {lib}; only the files the network rule lists may"
                )
            }
            Self::RunPath { by, path } => {
                write!(
                    f,
                    "{by} searches {path}; a search folder must start at its own ($ORIGIN) and stay in the stage"
                )
            }
            // `fmt` sends only the refusals above here; any other still reads as its name, never as nothing.
            other => write!(f, "{other:?}"),
        }
    }

    /// The texts of the refusals about how a staged file reads, which Qt and table the stage takes, and where Qt's
    /// folders sit.
    fn fmt_read(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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

    /// The texts of the refusals about what ships beside the program: the worker, its engine, voice files and packs.
    fn fmt_beside(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWorker(exe) => write!(f, "{exe} is missing; the worker ships beside the app"),
            Self::WorkerUiAccess(exe) => write!(f, "{exe} asks for uiAccess; the worker never may"),
            Self::NoFloor(lib) => {
                write!(f, "{lib} is missing; every processor runs the engine on it")
            }
            Self::DriverImport { by, lib } => {
                write!(f, "{by} imports {lib}; only the graphics-card part may")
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
mod tests {
    use super::*;

    #[test]
    fn a_stage_error_is_a_dev_error_that_reads_the_same() {
        let unplanned = StageError::Unplanned("x.dll".to_string());
        let text = "x.dll is not in the stage's list; only listed files ship";
        assert_eq!(unplanned.to_string(), text);
        let dev = DevError::from(unplanned.clone());
        assert_eq!(
            (dev.to_string(), dev),
            (text.to_string(), DevError::Stage(unplanned))
        );
    }

    #[test]
    fn the_engine_and_voice_refusals_name_their_file_on_one_line() {
        let (floor, by, lib, clip) = ("x64.dll", "ggml.dll", "vulkan-1.dll", "voice/en.wav");
        let driver = StageError::DriverImport {
            by: by.to_string(),
            lib: lib.to_string(),
        };
        let cases = [
            (StageError::NoFloor(floor.to_string()), vec![floor]),
            (driver, vec![by, lib]),
            (StageError::NoVoice(clip.to_string()), vec![clip]),
        ];
        for (error, names) in cases {
            let text = error.to_string();
            assert!(names.iter().all(|n| text.contains(n)), "{text}");
            assert!(!text.contains('\n'), "{text}");
        }
    }

    #[test]
    fn a_removed_stage_names_the_stage_error_that_removed_it() {
        let banned = StageError::Banned("tls/x.dll".to_string());
        let removed = DevError::StageRemoved(Box::new(banned.into()));
        let text = "tls/x.dll is a network, TLS or debug plugin; none ship; the stage was removed";
        assert_eq!(removed.to_string(), text);
    }
}
