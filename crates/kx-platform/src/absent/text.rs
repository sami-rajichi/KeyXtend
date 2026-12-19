//! The box and selection watches, the word packs, the clipboard and its writer, the web link and the folder reveal,
//! where the system has none yet.

use super::NOT_BUILT;
use kx_module_api::ports::{
    ClipConfig, ClipError, ClipNote, ClipPart, ClipRun, ClipWait, Clipboard, ClipboardWriter,
    FieldChange, FieldConfig, FieldError, FieldRun, FieldWatch, FileFact, FolderError, FolderPath,
    FolderReveal, Link, LinkError, PackError, PackView, SelConfig, SelError, SelRun,
    SelectionWatch, WebLink, WordPacks,
};
use kx_module_api::{Redacted, Secret};
use std::path::PathBuf;

/// No box can be watched or read.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFieldWatch;

impl FieldWatch for NoFieldWatch {
    fn watch(
        &self,
        _: FieldConfig,
        _: Box<dyn Fn(FieldChange) + Send>,
    ) -> Result<Box<dyn FieldRun>, FieldError> {
        Err(FieldError::Unavailable)
    }
}

/// No selection can be watched or read.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSelection;

impl SelectionWatch for NoSelection {
    fn watch(&self, _: SelConfig, _: Box<dyn Fn() + Send>) -> Result<Box<dyn SelRun>, SelError> {
        Err(SelError::Unavailable)
    }
}

/// No word pack shipped, for any language.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPacks;

impl WordPacks for NoPacks {
    fn open(&self, _: &str) -> Result<Option<Box<dyn PackView>>, PackError> {
        Ok(None)
    }

    fn pack_of(&self, _: &str) -> Option<String> {
        None
    }
}

/// No clipboard can be watched or read; each copied file reads as out of reach, so an insert skips it.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoClipboard;

impl Clipboard for NoClipboard {
    fn watch(
        &self,
        _: ClipConfig,
        _: Box<dyn Fn(ClipNote) + Send>,
    ) -> Result<Box<dyn ClipRun>, ClipError> {
        Err(ClipError::Refused)
    }

    fn files(&self, paths: &Redacted<Vec<PathBuf>>) -> Vec<FileFact> {
        vec![FileFact::Away; paths.expose().len()]
    }

    fn text(&self, _: ClipWait, _: usize) -> Result<Option<Secret>, ClipError> {
        Err(ClipError::Refused)
    }

    fn unmarked_text(&self, _: ClipWait, _: usize) -> Result<Option<Secret>, ClipError> {
        Err(ClipError::Refused)
    }
}

/// No clipboard can be written; it stays as it was.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoClipboardWriter;

impl ClipboardWriter for NoClipboardWriter {
    fn write(&self, _: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        Err(ClipError::Refused)
    }

    fn write_lent(&self, _: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        Err(ClipError::Refused)
    }

    fn write_kept(&self, _: &[ClipPart], _: ClipWait) -> Result<(), ClipError> {
        Err(ClipError::Refused)
    }
}

/// No browser opens a link.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoWebLink;

impl WebLink for NoWebLink {
    fn open(&self, _: &Link) -> Result<(), LinkError> {
        Err(LinkError::Unavailable)
    }
}

/// No file manager shows a folder.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFolderReveal;

impl FolderReveal for NoFolderReveal {
    fn show(&self, _: &FolderPath) -> Result<(), FolderError> {
        Err(FolderError::Refused(NOT_BUILT))
    }
}
