//! The texts of the import walk's refusals and of those about the programs.

use std::fmt;

use super::StageError;

impl StageError {
    /// The texts of the import walk's refusals: what a staged file needs, imports, searches and asks for.
    pub(super) fn fmt_walk(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
            Self::TooNew { by, version, base } => {
                write!(
                    f,
                    "{by} asks for {version}, which {base} does not offer programs; build the stage on {base}"
                )
            }
            // `fmt` sends only the refusals above here; any other still reads as its name, never as nothing.
            other => write!(f, "{other:?}"),
        }
    }

    /// The texts of the refusals about the programs: the app, the worker and the setup helper.
    pub(super) fn fmt_programs(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoExe(path) => write!(
                f,
                "no program in {path} where this system's table puts it; pick the build output"
            ),
            Self::NoWorker(exe) => write!(f, "{exe} is missing; the worker ships beside the app"),
            Self::WorkerUiAccess(exe) => write!(f, "{exe} asks for uiAccess; the worker never may"),
            Self::NoSetup(exe) => {
                write!(f, "{exe} is missing; the setup helper ships beside the app")
            }
            Self::SetupLevel(exe) => {
                write!(
                    f,
                    "{exe} must ask for an administrator and never for uiAccess"
                )
            }
            Self::SetupImport { exe, lib } => {
                write!(
                    f,
                    "{exe} imports {lib} at start; Windows may look for it beside the helper"
                )
            }
            // `fmt` sends only the refusals above here; any other still reads as its name, never as nothing.
            other => write!(f, "{other:?}"),
        }
    }
}
