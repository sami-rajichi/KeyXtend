//! The system's Save and folder dialogs through the `FileChooser` portal, which shows them in a process of its own, so no
//! worker of ours is needed. Their answers are checked by `kx_platform::snip`'s rules.

use super::{TABLE, Table, typed};
use crate::bus::Bus;
use crate::uri::to_path;
use crate::wayland::within;
use ashpd::Error;
use ashpd::desktop::ResponseError;
use ashpd::desktop::file_chooser::{FileFilter, OpenFileRequest, SaveFileRequest, SelectedFiles};
use kx_module_api::ports::{AskError, PickLimits};
use kx_platform::snip::{Dialogs, PickAsk};
use std::path::PathBuf;
use std::time::Duration;

/// The portal's dialogs, over a bus joined at the first.
#[derive(Default)]
pub struct PortalDialogs(Bus);

impl Dialogs for PortalDialogs {
    fn show(
        &self,
        ask: PickAsk<'static>,
        limits: &PickLimits,
    ) -> Result<Option<PathBuf>, AskError> {
        let t = TABLE.as_ref().ok_or(AskError::Failed)?;
        let bus = self.0.get(t.portal.wait()).ok_or(AskError::Failed)?;
        let wait = Duration::from_mins(limits.dialog_min.into());
        let answer = zbus::block_on(within(wait, chosen(t, bus, &ask)));
        let files = match answer.ok_or(AskError::Gone)? {
            Ok(files) => files,
            Err(Error::Response(ResponseError::Cancelled)) => return Ok(None),
            Err(_) => return Err(AskError::Failed),
        };
        let first = files.uris().first().ok_or(AskError::BadPath)?;
        let path = to_path(first.as_str()).ok_or(AskError::BadPath)?;
        named(path, &ask).map(Some)
    }
}

/// The user's answer to the dialog `ask` asks for.
async fn chosen(
    t: &Table,
    bus: zbus::Connection,
    ask: &PickAsk<'static>,
) -> Result<SelectedFiles, Error> {
    let title = t.portal.title.as_str();
    let request = match ask {
        PickAsk::Save {
            folder, name, kind, ..
        } => {
            let ext = kind.ext();
            let filter = FileFilter::new(&ext.to_uppercase()).glob(&(t.portal.glob.clone() + ext));
            let save = SaveFileRequest::default()
                .title(title)
                .current_name(name.as_ref())
                .current_folder(folder.as_ref())?
                .filter(filter);
            save.connection(Some(bus)).send().await
        }
        PickAsk::Folder { at, .. } => {
            let open = OpenFileRequest::default()
                .title(title)
                .directory(true)
                .current_folder(at.as_ref())?;
            open.connection(Some(bus)).send().await
        }
        PickAsk::Bye => return Err(Error::Response(ResponseError::Other)),
    };
    request?.response()
}

/// `path` with its kind's extension, which the portal adds to no name typed without one. The dialog asked about writing
/// over the name typed alone, so one that then names a file already there is refused.
fn named(path: PathBuf, ask: &PickAsk<'static>) -> Result<PathBuf, AskError> {
    let PickAsk::Save { kind, .. } = ask else {
        return Ok(path);
    };
    let whole = typed(&path, kind.ext());
    if whole != path && whole.symlink_metadata().is_ok() {
        return Err(AskError::BadPath);
    }
    Ok(whole)
}
