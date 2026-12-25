//! The app over the fake platform: temp folders with a portable data folder, a clock that moves only when told, the
//! fake injector and layouts on the captured EN, FR and AR tables, the fake mouse hook, scroll target, shortcuts, power
//! dialog, box watch, word packs, sealed store, clipboard, shelf, pictures and calendar, Quick-fill's notebook in
//! memory with seeded random bytes, boxes and places, the selection watch and web link, voice typing's speech, cloud
//! speech, model files, session watch and shelf, the new-version look, Snip's fakes (`snip`), and the shared fake UI
//! ports with a reveal and a look the rig keeps; a waker keeps every wake.

pub mod snip;

use crate::fakes::{ports, tray};
use keyxtend::boot::{Boot, Services, modules};
use keyxtend::hidden::Run;
use kx_crypto::MemoryStore;
use kx_mod_keyboard::BoardSpec;
use kx_mod_keyboard::spec::RowKey;
use kx_module_api::ports::{Date, Scan, TypingMode, TypingModeAsk};
use kx_module_api::{Bus, Event, HostOs, Module, Subscription};
use kx_platform::ships::Ships;
use kx_platform::{AppDirs, PORTABLE_DIR};
use kx_platform_fake::{
    FakeBoxes, FakeCalendar, FakeClipboard, FakeClipboardWriter, FakeClock, FakeCloud,
    FakeFieldWatch, FakeFolderReveal, FakeInjector, FakeLayoutSource, FakeModelFiles, FakeNews,
    FakePictures, FakePlaces, FakePlatform, FakePointerHook, FakePowerDialog, FakeRandom,
    FakeReveal, FakeScrollTarget, FakeSealedStore, FakeSelectionWatch, FakeSessionWatch, FakeShelf,
    FakeShortcuts, FakeSignIn, FakeSpeech, FakeSystemLook, FakeTray, FakeWebLink, FakeWordPacks,
};
use kx_settings::Files;
use kx_test_support::tempdir::TempDir;
use kx_ui::{UiPorts, Wake};
use snip::Snips;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The captured layout tables: English, French AZERTY and Arabic (102) AZERTY.
const GOLDEN: [&str; 3] = ["en-us", "fr-fr", "ar-tn"];
/// The longest a test waits for a module's thread; it never sleeps.
pub const WAIT: Duration = Duration::from_secs(10);
/// The calendar's day, hour, minute and offset east of UTC: Paris on 31 October 2026 at 16:32.
pub const TODAY: (u16, u8, u8) = (2026, 10, 31);
const NOW: (u8, u8, i16) = (16, 32, 60);
/// The seed of Quick-fill's random bytes, so its ids repeat from run to run.
const SEED: u64 = 9;
/// The app a hidden run is started from, a made-up short name as the probe gives it.
pub const APP: &str = "Claude";

/// The app's folders and fakes; the folders go when it drops.
pub struct Rig {
    /// The program's folder, holding the portable data folder.
    pub exe: TempDir,
    /// The per-user folder, which the portable edition leaves alone; held so it lives as long as the rig.
    _user: TempDir,
    /// The platform on those folders, whose clock every load shares.
    platform: Arc<FakePlatform>,
    /// Behind the input injector.
    pub injector: Arc<FakeInjector>,
    /// Behind the layout source, with the app in front on the first layout.
    pub layouts: Arc<FakeLayoutSource>,
    /// Behind the mouse hook.
    pub pointer: Arc<FakePointerHook>,
    /// Behind the scroll target.
    pub scroll: Arc<FakeScrollTarget>,
    /// Behind the shortcuts, knowing none until a test sets them.
    pub shortcuts: Arc<FakeShortcuts>,
    /// Behind the power dialog, which counts its opens.
    pub power: Arc<FakePowerDialog>,
    /// Behind the box watch, with focus on no box.
    pub field: Arc<FakeFieldWatch>,
    /// Behind the word packs, shipping no language until a test lists one.
    pub packs: Arc<FakeWordPacks>,
    /// Behind the sealed store, which counts its loads.
    pub sealed: Arc<FakeSealedStore>,
    /// Behind the tray icon.
    pub tray: Arc<FakeTray>,
    /// Behind the clipboard watch, which hears no copy until a test pushes one.
    pub clip: FakeClipboard,
    /// Behind the clipboard writer, which records each write.
    pub writer: FakeClipboardWriter,
    /// Behind the sealed shelf, empty.
    pub shelf: FakeShelf,
    /// Behind the pictures, which draw nothing until a test queues one.
    pub pics: FakePictures,
    /// Behind the calendar, on a fixed day.
    pub calendar: FakeCalendar,
    /// Behind the reveal, which records each folder it shows.
    pub reveal: Arc<FakeReveal>,
    /// Behind Quick-fill's notebook store, in memory, so a second load reads what the first saved.
    pub vault: Arc<MemoryStore>,
    /// Behind Quick-fill's random bytes, seeded.
    pub random: FakeRandom,
    /// Behind the backup boxes, which open and seal nothing until a test asks.
    pub boxes: FakeBoxes,
    /// Behind the backup places, with no folder.
    pub places: FakePlaces,
    /// Behind the selection watch, with focus on no box.
    pub sel: FakeSelectionWatch,
    /// Behind the web link, which records each link and opens none.
    pub web: Arc<FakeWebLink>,
    /// Behind the folder reveal, which records each folder it shows.
    pub folders: Arc<FakeFolderReveal>,
    /// Behind the system look, in the fake's own language until a test sets another.
    pub look: Arc<FakeSystemLook>,
    /// Behind speech, which opens a run on each ask and tells its notes on cue.
    pub speech: FakeSpeech,
    /// Behind cloud speech, which answers each run as the test scripts and holds the rest.
    pub cloud: FakeCloud,
    /// Behind the model files, with no drive until a test adds one.
    pub files: FakeModelFiles,
    /// Behind the new-version look, offline until a test names a version.
    pub news: FakeNews,
    /// Behind the session watch, which tells a lock or a sleep on cue.
    pub session: FakeSessionWatch,
    /// Behind voice typing's sealed shelf, empty.
    pub voice: FakeShelf,
    /// Behind the start at sign-in, with no entry until a test writes one.
    pub sign_in: Arc<FakeSignIn>,
    /// Behind Snip's ports, for either run.
    pub snip: Snips,
}

impl Rig {
    /// Fresh folders and fakes, with an empty portable data folder; the clipboard writer is of the clipboard's run.
    pub fn new() -> Self {
        let (exe, user, dirs) = folders();
        let platform = Arc::new(FakePlatform::new(dirs));
        let clip = FakeClipboard::new();
        Self {
            exe,
            _user: user,
            snip: Snips::new(&platform),
            platform,
            injector: Arc::new(FakeInjector::new()),
            layouts: Arc::new(FakeLayoutSource::golden(&GOLDEN).unwrap()),
            pointer: Arc::new(FakePointerHook::new()),
            scroll: Arc::new(FakeScrollTarget::new()),
            shortcuts: Arc::new(FakeShortcuts::new()),
            power: Arc::new(FakePowerDialog::new()),
            field: Arc::new(FakeFieldWatch::new()),
            packs: Arc::new(FakeWordPacks::new()),
            sealed: Arc::new(FakeSealedStore::new()),
            tray: tray(),
            writer: clip.writer(),
            clip,
            shelf: FakeShelf::new(),
            pics: FakePictures::new(),
            calendar: calendar(),
            reveal: Arc::new(FakeReveal::new()),
            vault: Arc::new(MemoryStore::new()),
            random: FakeRandom::new(SEED),
            boxes: FakeBoxes::new(),
            places: FakePlaces::new(),
            sel: FakeSelectionWatch::new(),
            web: Arc::new(FakeWebLink::new()),
            folders: Arc::new(FakeFolderReveal::new()),
            look: Arc::new(FakeSystemLook::new()),
            speech: FakeSpeech::new(),
            cloud: FakeCloud::new(),
            files: FakeModelFiles::new(),
            news: FakeNews::new(),
            session: FakeSessionWatch::new(),
            voice: FakeShelf::new(),
            sign_in: Arc::new(FakeSignIn::new()),
        }
    }

    /// The data folder's files.
    pub fn files(&self) -> Files {
        Files::new(&self.exe.path().join(PORTABLE_DIR))
    }

    /// The fake platform on the rig's folders; every load shares its clock.
    pub fn platform(&self) -> Arc<FakePlatform> {
        Arc::clone(&self.platform)
    }

    /// A handle to the platform's clock, which moves only when the test moves it.
    pub fn clock(&self) -> FakeClock {
        self.platform.clock_handle()
    }

    /// The app loaded over the fakes in a normal run with every module, as `main` loads it over the Windows adapter.
    pub fn load(&self) -> Boot {
        self.load_as(&Run::Normal)
    }

    /// The modules a fresh rig's normal run ships with every module offered, in the order the app adds them.
    pub fn shipped() -> Vec<Box<dyn Module>> {
        modules(&Self::new().load().hub, &Run::Normal, &Ships::every())
    }

    /// The app loaded over the fakes as `run` says, normal or hidden.
    pub fn load_as(&self, run: &Run) -> Boot {
        self.load_with(run, self.services(run), HostOs::Windows)
    }

    /// The app loaded over `services` as `run` says on `host`, with the rig's UI ports.
    pub fn load_with(&self, run: &Run, services: Services, host: HostOs) -> Boot {
        self.load_of(run, services, host, &Ships::every())
    }

    /// As `load_with`, for a copy that offers `ships` alone.
    pub fn load_of(&self, run: &Run, services: Services, host: HostOs, ships: &Ships) -> Boot {
        self.load_over(self.windows(), (run, host), services, ships)
    }

    /// The app loaded in a normal run on `screens`.
    #[cfg(feature = "gate-input")]
    pub fn load_on(&self, screens: Arc<dyn kx_platform::ui::Screens>) -> Boot {
        let (run, mut windows) = (Run::Normal, self.windows());
        windows.screens = screens;
        let on = (&run, HostOs::Windows);
        self.load_over(windows, on, self.services(&run), &Ships::every())
    }

    /// The app loaded as `run` says on `host`, over `windows`.
    fn load_over(
        &self,
        windows: UiPorts,
        (run, host): (&Run, HostOs),
        services: Services,
        ships: &Ships,
    ) -> Boot {
        Boot::load(self.platform(), services, windows, run, host, ships, None).unwrap()
    }

    /// The shared fake UI ports with those the rig keeps.
    fn windows(&self) -> UiPorts {
        UiPorts {
            reveal: self.reveal.clone(),
            look: self.look.clone(),
            esc: self.snip.esc.clone(),
            sign_in: self.sign_in.clone(),
            ..ports(self.tray.clone())
        }
    }

    /// The services over the rig's fakes for `run`; Snip's follow the run, as the app's do.
    pub fn services(&self, run: &Run) -> Services {
        Services {
            injector: self.injector.clone(),
            layouts: self.layouts.clone(),
            pointer: self.pointer.clone(),
            scroll: self.scroll.clone(),
            shortcuts: self.shortcuts.clone(),
            power: self.power.clone(),
            field: self.field.clone(),
            packs: self.packs.clone(),
            sealed: self.sealed.clone(),
            clipboard: Arc::new(self.clip.clone()),
            writer: Arc::new(self.writer.clone()),
            shelf: Arc::new(self.shelf.clone()),
            pictures: Arc::new(self.pics.clone()),
            calendar: Arc::new(self.calendar.clone()),
            vault: self.vault.clone(),
            random: Arc::new(self.random.clone()),
            boxes: Arc::new(self.boxes.clone()),
            places: Arc::new(self.places.clone()),
            selection: Arc::new(self.sel.clone()),
            link: self.web.clone(),
            folders: self.folders.clone(),
            speech: Arc::new(self.speech.clone()),
            cloud: Arc::new(self.cloud.clone()),
            models: Arc::new(self.files.clone()),
            news: Arc::new(self.news.clone()),
            session: Arc::new(self.session.clone()),
            voice_shelf: Arc::new(self.voice.clone()),
            snip: self.snip.ports(run),
        }
    }

    /// True once the started predict module settled in language `iso`: it opened that pack and heard the typing mode,
    /// so keys typed next follow both, as its thread asks for them only after the start.
    pub fn settled(&self, bus: &Bus, iso: &str) -> bool {
        // Handlers run in subscription order, so a mode this later ear hears reached predict first.
        let (_ear, modes) = hear::<TypingMode>(bus);
        if !self.packs.wait_opens(iso, 1, WAIT) {
            return false;
        }
        // Asked after predict's own ask, which went before its open; the keyboard answers both in order.
        bus.publish(&TypingModeAsk).unwrap();
        modes.recv_timeout(WAIT).is_ok()
    }
}

/// Fresh program and user folders, with an empty portable data folder in the first, and the app's view of them.
fn folders() -> (TempDir, TempDir, AppDirs) {
    let [exe, user] = ["app-exe", "app-user"].map(|name| TempDir::new(name).unwrap());
    std::fs::create_dir(exe.path().join(PORTABLE_DIR)).unwrap();
    let dirs = AppDirs {
        exe_dir: exe.path().to_path_buf(),
        user_dir: user.path().to_path_buf(),
    };
    (exe, user, dirs)
}

/// The fake calendar at `TODAY` and `NOW`.
fn calendar() -> FakeCalendar {
    let ((year, month, day), (hour, minute, offset)) = (TODAY, NOW);
    FakeCalendar::new(Date::new(year, month, day).unwrap(), hour, minute, offset)
}

/// Sends every `E` published on `bus` to the returned channel.
pub fn hear<E: Event + Clone>(bus: &Bus) -> (Subscription, Receiver<E>) {
    let (tx, rx) = mpsc::channel();
    let ear = bus.subscribe(move |e: &E| drop(tx.send(e.clone())));
    (ear.unwrap(), rx)
}

/// Every wake the hub hands the UI, oldest first.
pub type Wakes = Arc<Mutex<Vec<Wake>>>;

/// Sets `hub`'s waker to one that keeps each wake.
pub fn watch(hub: &kx_ui::Hub) -> Wakes {
    let wakes = Wakes::default();
    let seen = Arc::clone(&wakes);
    hub.set_waker(Box::new(move |w| seen.lock().unwrap().push(w)));
    wakes
}

/// The board id of the character key on scan code `sc`.
pub fn char_key(sc: u16) -> String {
    let spec = BoardSpec::shipped().unwrap();
    let mut keys = (0..spec.rows.len()).flat_map(|r| spec.row_keys(r));
    keys.find_map(|k| match k {
        RowKey::Char { id, sc: s } if s == Scan::new(sc) => Some(id),
        _ => None,
    })
    .unwrap()
}
