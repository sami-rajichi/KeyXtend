//! Folders and links on macOS (P15): the workspace opens them in Finder and the user's browser, so nothing starts as our
//! child.

use kx_module_api::ports::{Link, LinkError, WebLink};
use kx_platform::ui::{Reveal, RevealError};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};
use std::path::Path;

/// The code a refusal carries, as the workspace gives none.
const REFUSED: i32 = 0;

/// Opens links in the user's browser.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacWebLink;

impl WebLink for MacWebLink {
    fn open(&self, link: &Link) -> Result<(), LinkError> {
        let url = NSURL::URLWithString(&NSString::from_str(link.expose()));
        let url = url.ok_or(LinkError::BadChar)?;
        let opened = NSWorkspace::sharedWorkspace().openURL(&url);
        opened.then_some(()).ok_or(LinkError::Refused(REFUSED))
    }
}

/// Shows folders in Finder.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacReveal;

impl Reveal for MacReveal {
    fn show(&self, at: &Path) -> Result<(), RevealError> {
        if !at.is_dir() {
            return Err(RevealError::Missing);
        }
        folder(at)
            .then_some(())
            .ok_or(RevealError::Refused(REFUSED))
    }
}

/// Opens `folder` in Finder, or starts it when it is an app; false when the workspace says no.
pub(crate) fn folder(folder: &Path) -> bool {
    let Some(path) = folder.to_str() else {
        return false;
    };
    let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(path), true);
    NSWorkspace::sharedWorkspace().openURL(&url)
}
