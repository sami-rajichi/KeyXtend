//! The app starts in order on every system, over its adapter (`OsPlatform`): pinned folders, command line, hook, the
//! data folder's probe, one copy, Qt's environment while no other thread runs, hub and kernel with the modules the
//! system offers, log, modules, the hidden copies' questions, kernel thread, then Qt. It stops as Quit stops hearing
//! later copies, stops the modules and ends the UI, then `drain::stop` hides the tray icon and joins the kernel's
//! thread, and `drain::release` frees the session before it waits for the deletes.

mod given;

use given::{Given, peek_ui};
use keyxtend::args::{self, Flags, Input};
use keyxtend::boot::{Boot, BootError, Services};
use keyxtend::copy::{self, Became, Reach, Session, Start};
use keyxtend::hidden::{Asked, Deletes, Probed, Run};
use keyxtend::os::{Os, OsPlatform};
#[cfg(feature = "gate-voice")]
use keyxtend::played;
use keyxtend::relay::Relay;
use keyxtend::{UI_ACCESS, clip, drain, log, quiet, snip, vault, voice, words};
use kx_crypto::OsRandom;
use kx_kernel::KernelSettings;
use kx_module_api::HostOs;
use kx_module_api::ports::{CloudSpeech, MicSeal, PointerHook, Speech};
use kx_platform::Platform;
use kx_platform::speech::Assets;
use kx_settings::Files;
use kx_ui::{Hub, UiPorts};
use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

/// The app's version, for the first log line.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs the app to its end and says how it ended.
pub fn main() -> ExitCode {
    if let Err(e) = UI_ACCESS.then(OsPlatform::pin_dlls).transpose() {
        return fail(&e);
    }
    let (command, flags) = match args::read(env::args_os().skip(1).collect()) {
        Ok(parsed) => parsed,
        Err(e) => return fail(&e),
    };
    quiet::install(OsPlatform::release_now);
    let platform = match OsPlatform::open() {
        Ok(platform) => Arc::new(platform),
        Err(e) => return fail(&e),
    };
    let data = platform.dirs().data_dir();
    kx_platform::owned::data_folder(data.path());
    let probed = Run::probe(&*platform.hidden(), data.path());
    let files = Files::new(data.path());
    let ui = match peek_ui(&probed, &files) {
        Ok(ui) => ui,
        Err(e) => return fail(&e),
    };
    let (instance, reach) = (platform.instance(), Reach::of(&ui));
    let started = copy::begin(&*instance, command, flags.named, reach, thread::sleep);
    let (mut claim, ended) = match started {
        Start::Run { claim, ended } => (claim, ended),
        Start::Done => return ExitCode::SUCCESS,
        Start::Unanswered(e) => return fail(&format!("another copy runs but did not answer: {e}")),
        Start::Blind => return fail(&copy::BLIND),
    };
    let given = Given::prepare(&flags, &probed, &platform, ui);
    let relay = Arc::new(Relay::default());
    let heard = Arc::clone(&relay);
    let listened = claim.listen(Box::new(move |c| heard.hear(c)));
    let became = Became { listened, ended };
    let session = Session::new(claim);
    let (code, deletes) = run(&platform, &files, &relay, &session, &became, given);
    drain::release(&session, &deletes);
    tracing::info!("KeyXtend ended");
    code
}

/// Boots the kernel and the hub over `platform` for the `probed` run, as `flags` ask, logging into `files` unless
/// hidden, then runs Qt until the UI ends, the kernel's thread deafening `session` at Quit; it gives the deletes still
/// running.
fn run(
    platform: &Arc<OsPlatform>,
    files: &Files,
    relay: &Relay,
    session: &Session,
    became: &Became,
    Given {
        flags,
        probed,
        pinned,
        qt,
    }: Given<'_>,
) -> (ExitCode, Deletes) {
    let mut boot = match boot(platform, flags, &probed.run) {
        Ok(boot) => boot,
        Err(e) => {
            start_log(probed, None, files);
            return (fail(&e), Deletes::default());
        }
    };
    let _tray = TrayGuard(Arc::clone(&boot.hub));
    tell_booted(&boot, probed, files, became);
    #[cfg(feature = "gate-input")]
    warn_gate(flags.input);
    #[cfg(feature = "gate-voice")]
    warn_voice(flags.clip.as_deref());
    relay.attach(&boot.hub);
    kx_ui::install(Arc::clone(&boot.hub));
    if let Err(e) = boot.start() {
        tracing::error!(error = e.kind(), "the modules did not start");
    }
    let asked = probed.run.ask(platform.hidden(), &boot.kernel, &boot.hub);
    let deletes = asked.as_ref().map(Asked::deletes).unwrap_or_default();
    let (kernel, hub) = (boot.kernel, boot.hub);
    let ends = Some(session.clone());
    let kernel_thread = match drain::spawn(kernel, Arc::clone(&hub), boot.requests, asked, ends) {
        Ok(handle) => handle,
        Err(e) => return (fail(&e), deletes),
    };
    let code = crate::qt::run(&qt, pinned, OsPlatform::gpu, || {
        let _ = drain::stop(&hub, kernel_thread);
    });
    (code, deletes)
}

/// Opens the `probed` run's log from `boot`'s settings, then logs a clipboard or Snips folder that could not be made,
/// the version, and how this copy `became` the running one.
fn tell_booted(boot: &Boot, probed: &Probed, files: &Files, became: &Became) {
    start_log(probed, boot.kernel.kernel_settings(), files);
    if let Some(kind) = boot.no_clip_dir {
        tracing::warn!(error = %kind, "the clipboard folder could not be made, so its history may not save");
    }
    if let Some(kind) = boot.no_snip_dir {
        tracing::warn!(error = %kind, "the Snips folder could not be made, so a video may not record");
    }
    let ui_access = OsPlatform::ui_access();
    tracing::info!(version = VERSION, ui_access, "KeyXtend started");
    became.tell();
}

/// The hub and kernel over `platform` for `run` with the modules the system offers, settings loaded; the learned words,
/// clipboard history, Quick-fill's notebook and voice history keep their own sealed folder and key, or memory alone in
/// a hidden run; `flags` choose the mouse hook and, in the voice gate build, the played clip.
fn boot(platform: &Arc<OsPlatform>, flags: &Flags, run: &Run) -> Result<Boot, BootError> {
    let (dirs, ships) = (platform.dirs(), OsPlatform::ships()?);
    let sealed = dirs.data_dir().path().join(words::SEALED_DIR);
    let guard = || platform.key_guard();
    let shelf = run.shelf(clip::folder(dirs), guard, platform.disk_room());
    let vault = run.store(vault::folder(dirs), guard);
    let voice_shelf = run.shelf(voice::folder(dirs), guard, platform.disk_room());
    let services = Services {
        injector: platform.injector(),
        layouts: platform.layouts(),
        pointer: pointer(platform, flags.input),
        scroll: platform.scroll_target(),
        shortcuts: platform.shortcuts(),
        power: platform.power_dialog(),
        field: platform.field_watch(),
        packs: platform.word_packs(words::pack_dirs(&dirs.exe_dir)),
        sealed: run.store(sealed, guard),
        clipboard: platform.clipboard(),
        writer: platform.clipboard_writer(),
        shelf,
        pictures: platform.pictures(),
        calendar: platform.calendar(),
        vault,
        random: Arc::new(OsRandom),
        boxes: platform.boxes(),
        places: platform.places(),
        selection: platform.selection_watch(),
        link: platform.web_link(),
        folders: platform.folder_reveal(),
        speech: speech(platform, &dirs.exe_dir, flags),
        cloud: cloud(platform, flags),
        models: platform.model_files(),
        session: platform.session_watch(),
        voice_shelf,
        snip: snip::Ports::of(platform.kit(), run, MicSeal::new()),
    };
    let (ui, host) = (ports(platform), HostOs::current());
    Boot::load(platform.clone(), services, ui, run, host, &ships)
}

/// Speech by the worker beside the program in `exe_dir`, with the shipped voice files, or by the gate worker playing
/// the clip `flags` name.
fn speech(platform: &OsPlatform, exe_dir: &Path, flags: &Flags) -> Arc<dyn Speech> {
    let assets = voice::assets(exe_dir);
    played(platform, flags, exe_dir, &assets).unwrap_or_else(|| platform.speech(assets))
}

/// Speech by the gate worker beside the program in `exe_dir`, on `platform`'s clock, playing the clip `flags` name;
/// none without one. The parse already refused a clip whose path is not UTF-8, the only other none.
#[cfg(feature = "gate-voice")]
fn played(
    platform: &OsPlatform,
    flags: &Flags,
    exe_dir: &Path,
    assets: &Assets,
) -> Option<Arc<dyn Speech>> {
    let clip = flags.clip.as_deref()?;
    played::speech(exe_dir, platform.clock(), assets.clone(), clip)
}

/// None: only the voice gate build plays a clip.
#[cfg(not(feature = "gate-voice"))]
fn played(_: &OsPlatform, _: &Flags, _: &Path, _: &Assets) -> Option<Arc<dyn Speech>> {
    None
}

/// Cloud speech by the worker; the voice gate build playing a clip logs each cloud dictation's service.
fn cloud(platform: &OsPlatform, flags: &Flags) -> Arc<dyn CloudSpeech> {
    let cloud = platform.cloud_speech();
    #[cfg(feature = "gate-voice")]
    let cloud = if flags.clip.is_some() {
        played::cloud(cloud)
    } else {
        cloud
    };
    #[cfg(not(feature = "gate-voice"))]
    let _ = flags;
    cloud
}

/// The mouse hook on `input`: the hand's, or in the gate-only build the gate tool's.
fn pointer(platform: &OsPlatform, input: Input) -> Arc<dyn PointerHook> {
    match input {
        Input::Hand => platform.pointer_hook(),
        #[cfg(feature = "gate-input")]
        Input::Sim => platform.sim_pointer_hook(),
    }
}

/// Warns once that the engine takes the gate tool's input; only the gate-only build can. Its `flag` field keeps the
/// flag's text whole in a release exe, which is what the stage check looks for.
#[cfg(feature = "gate-input")]
fn warn_gate(input: Input) {
    if input == Input::Sim {
        let flag = args::SIM_INPUT;
        tracing::warn!(
            flag,
            "simulated mouse input: a gate build, never for daily use"
        );
    }
}

/// Warns once that the worker plays a file in place of the microphone; only the voice gate build can. Its `flag` field
/// keeps the flag's text whole in a release exe, which the stage check refuses; the clip's path is never logged.
#[cfg(feature = "gate-voice")]
fn warn_voice(clip: Option<&Path>) {
    if clip.is_some() {
        let flag = args::SOUND_FLAG;
        tracing::warn!(
            flag,
            "played sound in place of the microphone: a gate build, never for daily use"
        );
    }
}

/// Every UI port from the system's adapter, the tray icon too.
fn ports(platform: &OsPlatform) -> UiPorts {
    UiPorts {
        guard: platform.guard(),
        screens: platform.screens(),
        look: platform.look(),
        backdrop: platform.backdrop(),
        tray: platform.tray(),
        memory: platform.memory(),
        speaker: platform.speaker(),
        reveal: platform.reveal(),
        esc: platform.esc(),
        apps: platform.apps(),
    }
}

/// Opens the `probed` run's log in `files` unless hidden, from the `loaded` settings or the defaults; logs the probe.
fn start_log(probed: &Probed, loaded: Option<KernelSettings>, files: &Files) {
    match probed.run.log(loaded, files) {
        Some(opened) => {
            let _ = log::install(opened);
        }
        None => eprintln!("no log this run: the kernel's settings did not read"),
    }
    probed.tell();
}

/// Removes the tray icon when this thread unwinds or returns early; the hub itself never drops.
struct TrayGuard(Arc<Hub>);

impl Drop for TrayGuard {
    fn drop(&mut self) {
        self.0.tray_hide();
    }
}

/// Says why the app stops, on standard error and in the log once it is open, and gives the failure code.
fn fail(why: &dyn std::fmt::Display) -> ExitCode {
    eprintln!("KeyXtend stopped: {why}");
    tracing::error!(error = %why, "KeyXtend stopped");
    ExitCode::FAILURE
}
