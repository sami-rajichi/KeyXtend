//! Snip's ports on Linux (ADR-0089): the freeze over X11 or the Screenshot portal, the Snips folder and the portal's
//! dialogs. Nothing records or plays a video there yet, so both video keys dim.

use super::typing;
use crate::snip::{Guarded, Kit};
use kx_crypto::DiskRoom;
use kx_module_api::ports::{
    FileAsk, FolderPath, MediaOpen, MicSeal, Pictures, Recorder, ScreenFreeze, SnipFolder,
};
use kx_platform::absent::{NoMediaOpen, NoRecorder};
use kx_platform::snip::{CheckedFileAsk, DiskSnips, Freezer, Room};
use kx_platform::{Platform, owned, snip_dirs};
use kx_platform_linux::disk::LinuxDiskRoom;
use kx_platform_linux::snip::{LinuxDesk, PortalDialogs};
use kx_platform_linux::{LinuxPlatform, Server};
use std::io;
use std::path::Path;
use std::sync::Arc;

/// The free bytes of the disk that holds the Snips folder.
struct Disk;

impl Room for Disk {
    fn free(&self, folder: &Path) -> io::Result<u64> {
        LinuxDiskRoom.free(folder)
    }
}

impl Kit for LinuxPlatform {
    fn freeze(&self) -> Arc<dyn ScreenFreeze> {
        let desk = match typing(self).0 {
            Server::X11 => LinuxDesk::x11(),
            Server::Wayland => LinuxDesk::wayland(pictures(self)),
        };
        Arc::new(Freezer::new(desk))
    }

    fn folder(&self, hidden: bool) -> Arc<dyn SnipFolder> {
        let (snips, _) = snip_dirs(self.dirs().data_dir().path());
        let snips = (!hidden).then(|| FolderPath::new(snips).ok()).flatten();
        Arc::new(DiskSnips::new(snips, Arc::new(Disk)))
    }

    fn recorder(&self, _: MicSeal, _: Arc<dyn SnipFolder>) -> Arc<dyn Recorder> {
        Arc::new(NoRecorder)
    }

    fn dialogs(&self, folder: Arc<dyn SnipFolder>) -> Arc<dyn FileAsk> {
        Arc::new(CheckedFileAsk::over(PortalDialogs::default(), folder))
    }

    fn player(&self, _: Arc<dyn SnipFolder>) -> Arc<dyn MediaOpen> {
        Arc::new(NoMediaOpen)
    }

    fn guarded(&self) -> Guarded {
        owned::guarded
    }
}

/// The media worker's pictures, which read the portal's screenshot.
fn pictures(os: &LinuxPlatform) -> Arc<dyn Pictures> {
    super::Os::pictures(os)
}
