//! `Os` on Windows: every provider is the Windows adapter's own, and the pinned build's steps run.

use super::{Os, Powers};
use crate::boot::BootError;
use crate::snip::Kit;
use kx_crypto::{DiskRoom, KeyGuard};
use kx_module_api::ports::{
    Boxes, Calendar, Clipboard, ClipboardWriter, CloudSpeech, FieldWatch, FolderReveal,
    InputInjector, LayoutSource, ModelFiles, News, Pictures, Places, PointerHook, PowerDialog,
    ScrollTarget, SelectionWatch, SessionWatch, Shortcuts, Speech, WebLink, WordPacks,
};
use kx_platform::ships::{Ships, ShipsError};
use kx_platform::speech::Assets;
use kx_platform::ui::{
    Alert, Backdrop, EscWatch, Hidden, Instance, Memory, OpenApps, Reveal, Screens, SignIn,
    Speaker, SystemLook, TaskButton, Tray, WindowGuard,
};
use kx_platform_windows::{WinAlert, WindowsPlatform as Win, crash, dll, gpu, uiaccess};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

impl Os for Win {
    fn open() -> Result<Self, BootError> {
        Ok(Self::new()?)
    }

    fn ships() -> Result<Ships, ShipsError> {
        kx_platform_windows::ships()
    }

    fn private_crashes() -> io::Result<()> {
        crash::keep_private()
    }

    fn pin_dlls() -> Result<(), BootError> {
        Ok(dll::pin()?)
    }

    #[cfg(kx_pinned)]
    fn pins() -> Option<&'static str> {
        Some(uiaccess::switch::PINS)
    }

    fn release_now() {
        kx_platform_windows::release_now();
    }

    fn gpu() -> Option<u32> {
        gpu::low_power_adapter()
    }

    fn alert() -> &'static dyn Alert {
        &WinAlert
    }

    fn powers() -> Powers {
        if uiaccess::active() {
            Powers::Full
        } else {
            Powers::Simple
        }
    }

    fn kit(&self) -> &dyn Kit {
        self
    }

    fn injector(&self) -> Arc<dyn InputInjector> {
        Win::injector(self)
    }

    fn layouts(&self) -> Arc<dyn LayoutSource> {
        Win::layouts(self)
    }

    fn pointer_hook(&self) -> Arc<dyn PointerHook> {
        Win::pointer_hook(self)
    }

    #[cfg(feature = "gate-input")]
    fn sim_pointer_hook(&self) -> Arc<dyn PointerHook> {
        Win::sim_pointer_hook(self)
    }

    fn scroll_target(&self) -> Arc<dyn ScrollTarget> {
        Win::scroll_target(self)
    }

    fn shortcuts(&self) -> Arc<dyn Shortcuts> {
        Win::shortcuts(self)
    }

    fn power_dialog(&self) -> Arc<dyn PowerDialog> {
        Win::power_dialog(self)
    }

    fn field_watch(&self) -> Arc<dyn FieldWatch> {
        Win::field_watch(self)
    }

    fn word_packs(&self, dirs: Vec<PathBuf>) -> Arc<dyn WordPacks> {
        Win::word_packs(self, dirs)
    }

    fn clipboard(&self) -> Arc<dyn Clipboard> {
        Win::clipboard(self)
    }

    fn clipboard_writer(&self) -> Arc<dyn ClipboardWriter> {
        Win::clipboard_writer(self)
    }

    fn pictures(&self) -> Arc<dyn Pictures> {
        Win::pictures(self)
    }

    fn calendar(&self) -> Arc<dyn Calendar> {
        Win::calendar(self)
    }

    fn boxes(&self) -> Arc<dyn Boxes> {
        Win::boxes(self)
    }

    fn places(&self) -> Arc<dyn Places> {
        Win::places(self)
    }

    fn selection_watch(&self) -> Arc<dyn SelectionWatch> {
        Win::selection_watch(self)
    }

    fn web_link(&self) -> Arc<dyn WebLink> {
        Win::web_link(self)
    }

    fn folder_reveal(&self) -> Arc<dyn FolderReveal> {
        Win::folder_reveal(self)
    }

    fn speech(&self, assets: Assets) -> Arc<dyn Speech> {
        Win::speech(self, assets)
    }

    fn cloud_speech(&self) -> Arc<dyn CloudSpeech> {
        Win::cloud_speech(self)
    }

    fn model_files(&self) -> Arc<dyn ModelFiles> {
        Win::model_files(self)
    }

    fn news(&self) -> Arc<dyn News> {
        Win::news(self)
    }

    fn session_watch(&self) -> Arc<dyn SessionWatch> {
        Win::session_watch(self)
    }

    fn key_guard(&self) -> Box<dyn KeyGuard> {
        Win::key_guard(self)
    }

    fn disk_room(&self) -> Box<dyn DiskRoom> {
        Win::disk_room(self)
    }

    fn guard(&self) -> Arc<dyn WindowGuard> {
        Win::guard(self)
    }

    fn screens(&self) -> Arc<dyn Screens> {
        Win::screens(self)
    }

    fn look(&self) -> Arc<dyn SystemLook> {
        Win::look(self)
    }

    fn backdrop(&self) -> Arc<dyn Backdrop> {
        Win::backdrop(self)
    }

    fn tray(&self) -> Arc<dyn Tray> {
        Win::tray(self)
    }

    fn task(&self) -> Arc<dyn TaskButton> {
        self.task()
    }

    fn memory(&self) -> Arc<dyn Memory> {
        Win::memory(self)
    }

    fn speaker(&self) -> Arc<dyn Speaker> {
        Win::speaker(self)
    }

    fn reveal(&self) -> Arc<dyn Reveal> {
        Win::reveal(self)
    }

    fn esc(&self) -> Arc<dyn EscWatch> {
        Win::esc(self)
    }

    fn apps(&self) -> Arc<dyn OpenApps> {
        Win::apps(self)
    }

    fn sign_in(&self) -> Arc<dyn SignIn> {
        Win::sign_in(self)
    }

    fn instance(&self) -> Arc<dyn Instance> {
        Win::instance(self)
    }

    fn hidden(&self) -> Arc<dyn Hidden> {
        Win::hidden(self)
    }
}
