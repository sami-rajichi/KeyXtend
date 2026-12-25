//! The app before Qt: the hub first, with the clipboard history's and Snip's folders where they ship, then the kernel
//! with the platform's services and every shipped module, readied for a normal or a hidden run. The hub hears the
//! kernel's bus before the settings load, so no notice is missed; the app opens its log between load and start.

use crate::hidden::Run;
use crate::{about, signin, snip};
use kx_kernel::{KERNEL, Kernel, KernelError, Policy};
use kx_module_api::page::SIGN_IN;
use kx_module_api::ports::{
    Boxes, BoxesKey, Calendar, CalendarKey, Clipboard, ClipboardKey, ClipboardWriter,
    ClipboardWriterKey, CloudSpeech, CloudSpeechKey, FieldWatch, FieldWatchKey, FolderReveal,
    FolderRevealKey, InputInjector, InputInjectorKey, LayoutSource, LayoutSourceKey, ModelFiles,
    ModelFilesKey, News, NewsKey, Pictures, PicturesKey, Places, PlacesKey, PointerHook,
    PointerHookKey, PowerDialog, PowerDialogKey, Random, RandomKey, ScrollTarget, ScrollTargetKey,
    SealedShelf, SealedShelfKey, SealedStore, SealedStoreKey, SelectionWatch, SelectionWatchKey,
    SessionWatch, SessionWatchKey, Shortcuts, ShortcutsKey, Speech, SpeechKey, VaultStoreKey,
    VoiceShelfKey, WebLink, WebLinkKey, WordPacks, WordPacksKey,
};
use kx_module_api::{HostOs, Module, ModuleId, Subscription};
use kx_platform::ships::{CLIPBOARD, SNIP, Ships};
use kx_platform::{AppDirs, Platform};
use kx_ui::{Hub, Request, SIMPLE_ROW, SimpleWay, UiModule, UiPorts};
use std::error::Error;
use std::io::ErrorKind;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

/// The clipboard history's settings row for the system's history shortcut, which does nothing where there is none.
const HISTORY_ROW: &str = "history_key";

/// Why the app could not boot, for the log.
pub type BootError = Box<dyn Error + Send + Sync>;

/// The services the platform adapter hands the kernel.
pub struct Services {
    /// Types into the app in front.
    pub injector: Arc<dyn InputInjector>,
    /// Reads the OS keyboard layouts.
    pub layouts: Arc<dyn LayoutSource>,
    /// The mouse hook the mouse module's hold engine runs on.
    pub pointer: Arc<dyn PointerHook>,
    /// Scrolls what the user pointed at, for the scroll module.
    pub scroll: Arc<dyn ScrollTarget>,
    /// Sends the system shortcuts, for the keyboard's shortcuts layer.
    pub shortcuts: Arc<dyn Shortcuts>,
    /// Opens the system's power dialog, for the power module.
    pub power: Arc<dyn PowerDialog>,
    /// Watches the focused box, for the modules that read typed text.
    pub field: Arc<dyn FieldWatch>,
    /// Opens the word packs, for prediction.
    pub packs: Arc<dyn WordPacks>,
    /// Keeps the learned words sealed, for prediction.
    pub sealed: Arc<dyn SealedStore>,
    /// Watches copies and checks copied files, for the clipboard history.
    pub clipboard: Arc<dyn Clipboard>,
    /// Sets the clipboard for each paste, for the clipboard history.
    pub writer: Arc<dyn ClipboardWriter>,
    /// Keeps the clipboard history sealed in day folders.
    pub shelf: Arc<dyn SealedShelf>,
    /// Draws the history's thumbnails and previews in the media worker.
    pub pictures: Arc<dyn Pictures>,
    /// The local day, for the history's day folders and Quick-fill's stamps.
    pub calendar: Arc<dyn Calendar>,
    /// Keeps Quick-fill's notebook sealed in its own folder, under its own key.
    pub vault: Arc<dyn SealedStore>,
    /// The OS's random bytes, for Quick-fill's ids and made passwords.
    pub random: Arc<dyn Random>,
    /// Seals and opens Quick-fill's backup boxes in the vault worker.
    pub boxes: Arc<dyn Boxes>,
    /// The folders and drives Quick-fill's backup boxes go to.
    pub places: Arc<dyn Places>,
    /// Watches the focused box's selection, for the selection chips.
    pub selection: Arc<dyn SelectionWatch>,
    /// Opens a page in the user's browser: Translate's, a cloud service's or the download page.
    pub link: Arc<dyn WebLink>,
    /// Shows the voice models folder in the file manager (ADR-0046).
    pub folders: Arc<dyn FolderReveal>,
    /// Records and transcribes in the worker's `voice` job, for voice typing.
    pub speech: Arc<dyn Speech>,
    /// Sends a dictation's speech at Stop to the service the user picked, in the worker's `speech-net` job (ADR-0047).
    pub cloud: Arc<dyn CloudSpeech>,
    /// Lists, downloads and checks the voice model files, in the worker's `fetch` job.
    pub models: Arc<dyn ModelFiles>,
    /// Reads which version is the newest, in the worker's `news` job (ADR-0111).
    pub news: Arc<dyn News>,
    /// Tells a lock or a sleep, so a dictation stops and wipes.
    pub session: Arc<dyn SessionWatch>,
    /// Keeps voice typing's history, recordings and counts sealed in its own folder, under its own key.
    pub voice_shelf: Arc<dyn SealedShelf>,
    /// Snip's freeze, Snips folder, recorder, dialogs and player, with the app's microphone seal (ADR-0056).
    pub snip: snip::Ports,
}

/// Makes the clipboard history's folder and hands it to the hub, unless `run` is hidden; why it could not be made.
fn clip_dir(hub: &Hub, run: &Run, dirs: &AppDirs) -> Option<ErrorKind> {
    let folder = crate::clip::folder(dirs);
    let missed = run.make_dir(&folder);
    if !run.is_hidden() {
        hub.set_clip_folder(folder);
    }
    missed
}

/// The modules this build ships for `run` of those the system `ships`; the `ui` module feeds `hub`, and the keyboard
/// shows the hub's host.
#[must_use]
pub fn modules(hub: &Arc<Hub>, run: &Run, ships: &Ships) -> Vec<Box<dyn Module>> {
    let mut list = picked(run, hub.host(), ships);
    list.push(Box::new(UiModule::new(Arc::clone(hub))));
    list
}

/// The modules the build's features pick (one feature per module) that the system `ships`, the keyboard showing
/// `host`'s keys; voice typing keeps nothing when `run` is hidden (ADR-0037).
#[allow(
    unused_mut,
    unused_variables,
    clippy::vec_init_then_push,
    reason = "each push sits behind its module's feature, and a build may turn them all off"
)]
fn picked(run: &Run, host: HostOs, ships: &Ships) -> Vec<Box<dyn Module>> {
    let mut list: Vec<Box<dyn Module>> = Vec::new();
    #[cfg(feature = "mod-layouts")]
    list.push(Box::new(kx_mod_layouts::LayoutsModule));
    #[cfg(feature = "mod-keyboard")]
    list.push(Box::new(kx_mod_keyboard::KeyboardModule::new(host)));
    #[cfg(feature = "mod-mouse")]
    list.push(Box::new(kx_mod_mouse::MouseModule::default()));
    #[cfg(feature = "mod-scroll")]
    list.push(Box::new(kx_mod_scroll::ScrollModule::default()));
    #[cfg(feature = "mod-power")]
    list.push(Box::new(kx_mod_power::PowerModule::default()));
    #[cfg(feature = "mod-news")]
    if let Some(mine) = crate::news::mine() {
        list.push(Box::new(kx_mod_news::NewsModule::new(mine)));
    }
    #[cfg(feature = "mod-predict")]
    list.push(Box::new(kx_mod_predict::PredictModule::default()));
    #[cfg(feature = "mod-clipboard")]
    list.push(Box::new(kx_mod_clipboard::ClipboardModule::default()));
    #[cfg(feature = "mod-vault")]
    list.push(Box::new(kx_mod_vault::VaultModule::default()));
    #[cfg(feature = "mod-selection")]
    list.push(Box::new(kx_mod_selection::SelectionModule::default()));
    #[cfg(feature = "mod-voice")]
    list.push(Box::new(if run.is_hidden() {
        kx_mod_voice::VoiceModule::hidden()
    } else {
        kx_mod_voice::VoiceModule::new()
    }));
    #[cfg(feature = "mod-snip")]
    list.push(Box::new(kx_mod_snip::SnipModule::new()));
    list.retain(|m| ships.offers(m.manifest().id));
    list
}

/// The layout source the kernel serves: the platform's, which debug builds wrap so the churn can turn Caps Lock over.
fn layout_source(source: Arc<dyn LayoutSource>) -> Arc<dyn LayoutSource> {
    #[cfg(debug_assertions)]
    let source = crate::layouts_debug::wrap(source);
    source
}

/// The grants: each shipped module may use what its manifest declares, since the app vouches for what it ships.
#[must_use]
pub fn policy(modules: &[Box<dyn Module>]) -> Policy {
    let manifests = modules.iter().map(|m| m.manifest());
    manifests.fold(Policy::new(), |p, m| p.allow(m.id, m.capabilities))
}

/// Registers each of `services` with `kernel` under its key.
fn provide(kernel: &mut Kernel, services: Services) -> Result<(), KernelError> {
    kernel.provide_platform::<InputInjectorKey>(services.injector)?;
    kernel.provide_platform::<LayoutSourceKey>(layout_source(services.layouts))?;
    kernel.provide_platform::<PointerHookKey>(services.pointer)?;
    kernel.provide_platform::<ScrollTargetKey>(services.scroll)?;
    kernel.provide_platform::<ShortcutsKey>(services.shortcuts)?;
    kernel.provide_platform::<PowerDialogKey>(services.power)?;
    kernel.provide_platform::<FieldWatchKey>(services.field)?;
    kernel.provide_platform::<WordPacksKey>(services.packs)?;
    kernel.provide_platform::<SealedStoreKey>(services.sealed)?;
    kernel.provide_platform::<ClipboardKey>(services.clipboard)?;
    kernel.provide_platform::<ClipboardWriterKey>(services.writer)?;
    kernel.provide_platform::<SealedShelfKey>(services.shelf)?;
    kernel.provide_platform::<PicturesKey>(services.pictures)?;
    kernel.provide_platform::<CalendarKey>(services.calendar)?;
    kernel.provide_platform::<VaultStoreKey>(services.vault)?;
    kernel.provide_platform::<RandomKey>(services.random)?;
    kernel.provide_platform::<BoxesKey>(services.boxes)?;
    kernel.provide_platform::<PlacesKey>(services.places)?;
    kernel.provide_platform::<SelectionWatchKey>(services.selection)?;
    kernel.provide_platform::<WebLinkKey>(services.link)?;
    kernel.provide_platform::<FolderRevealKey>(services.folders)?;
    kernel.provide_platform::<SpeechKey>(services.speech)?;
    kernel.provide_platform::<CloudSpeechKey>(services.cloud)?;
    kernel.provide_platform::<ModelFilesKey>(services.models)?;
    kernel.provide_platform::<NewsKey>(services.news)?;
    kernel.provide_platform::<SessionWatchKey>(services.session)?;
    kernel.provide_platform::<VoiceShelfKey>(services.voice_shelf)?;
    services.snip.provide(kernel)
}

/// The hub, the kernel and the queue of the UI's requests, before Qt runs.
pub struct Boot {
    /// Starts, stops and contains the modules.
    pub kernel: Kernel,
    /// What the UI and the modules share.
    pub hub: Arc<Hub>,
    /// Try again, answers and Quit, which the kernel's thread drains.
    pub requests: Receiver<Request>,
    /// The hub hears the kernel's notices, mouse-assist and scroll events while these live.
    pub heard: Vec<Subscription>,
    /// Why the history's folder could not be made; the run says so once its log is open.
    pub no_clip_dir: Option<ErrorKind>,
    /// Why the Snips folder or its unsaved part could not be made; the run says so too.
    pub no_snip_dir: Option<ErrorKind>,
    /// The simple way's note this copy shows once its modules started; none where it never applies.
    pub simple: Option<SimpleWay>,
}

impl Boot {
    /// Makes the hub on `host` with the history chord's keys, what the About page tells and the data folder, and the
    /// folders of the shipped clipboard history and Snip unless `run` is hidden. Then readies the kernel for `run` with
    /// `services` and every module the system `ships`, hides the settings rows that do nothing there, the `simple` way's
    /// switch too where this copy shows no note, and loads the settings; nothing starts.
    ///
    /// # Errors
    /// When the hub's compiled-in data is broken, or the kernel or its bus refuses a step.
    pub fn load(
        platform: Arc<dyn Platform>,
        services: Services,
        ports: UiPorts,
        run: &Run,
        host: HostOs,
        ships: &Ships,
        simple: Option<SimpleWay>,
    ) -> Result<Self, BootError> {
        let no_entry = (!signin::offered(&*ports.sign_in, run)).then_some((KERNEL, SIGN_IN));
        let (hub, requests) = Hub::new(ports, host)?;
        let chord = services.shortcuts.history_keys();
        let no_chord = chord.is_none().then_some((CLIPBOARD, HISTORY_ROW));
        hub.set_history_chord(chord);
        if !run.is_hidden() {
            hub.set_settings_folder(platform.dirs().data_dir().path().to_path_buf());
        }
        let no_about = about::hand(&hub, &platform.dirs().exe_dir, &services.link);
        let modules = modules(&hub, run, ships);
        let shipped = |id: ModuleId| modules.iter().any(|m| m.manifest().id == id);
        let no_clip_dir = shipped(CLIPBOARD).then(|| clip_dir(&hub, run, platform.dirs()));
        let no_snip_dir =
            shipped(SNIP).then(|| snip::make(run, platform.dirs(), services.snip.guarded));
        let (no_clip_dir, no_snip_dir) = (no_clip_dir.flatten(), no_snip_dir.flatten());
        let mut kernel = Kernel::new(platform, policy(&modules));
        run.ready(&mut kernel, &hub)?;
        provide(&mut kernel, services)?;
        for module in modules {
            kernel.add(module)?;
        }
        let no_simple = simple.is_none().then_some((kx_ui::ID, SIMPLE_ROW));
        let no_rows = [no_chord, no_entry, no_simple]
            .into_iter()
            .flatten()
            .chain(no_about);
        for (owner, key) in ships.hides().chain(no_rows).chain(run.hides()) {
            kernel.hide_row(owner, key)?;
        }
        let heard = hub.listen(&kernel.bus())?;
        kernel.load()?;
        Ok(Self {
            kernel,
            hub,
            requests,
            heard,
            no_clip_dir,
            no_snip_dir,
            simple,
        })
    }

    /// Starts every module it can, their notices gone to the hub already, then shows the simple way's note where this
    /// copy has one and `[ui]` says so.
    ///
    /// # Errors
    /// `WrongPhase` when the modules started already.
    pub fn start(&mut self) -> Result<(), KernelError> {
        self.kernel.start()?;
        if let Some(way) = self.simple {
            self.hub.tell_simple(way);
        }
        Ok(())
    }
}
