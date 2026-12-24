//! The app from start to stop over the fake platform, without Qt: every module starts and types, Quit stops them and
//! ends the UI, a second copy's commands reach the running one, a start that hangs is ended once its set time is over,
//! three starts end a hanging one once, the kernel's thread keeps going after a refusal, the language shown always
//! matches the legends, the pointer hook, the scroll target, the power dialog, the box watch and the sealed store reach
//! only the modules holding their gate, the shortcuts reach the keyboard's layer, the pad scrolls, the Power key opens
//! the dialog, prediction opens the language in front, a copy goes from the clipboard history's panel back into the app
//! through the keyboard, Quick-fill types a saved login through the keyboard and keeps what it saved, the selection
//! chips watch and Translate opens in the language the user chose, a dictation's text goes out through the keyboard, a
//! snip shows through the ui, a new version is looked for after a yes alone, the About page opens its own pages alone,
//! a hidden run writes nothing in its data folder, the Settings probe times a keyboard and a clipboard write, a start
//! at sign-in stays or ends as the person chose, the simple way's note shows until the person says no more, a macOS
//! load shows macOS's system key and the platform's chord, and the copy that is filmed for the book shows the made-up
//! lists as the picture tool expects them and has its windows where that foretells them.

#![allow(
    clippy::unwrap_used,
    reason = "these fixtures run only in tests, where a failed setup should fail the test"
)]

mod about;
mod clip;
mod desk;
#[path = "../common/fakes.rs"]
mod fakes;
mod hidden;
mod hosted;
mod lang;
mod news;
mod pick;
#[cfg(feature = "gate-input")]
mod posed;
mod power;
mod predict;
mod rig;
mod scroll;
mod second;
mod sel;
mod setfolder;
mod ships;
mod signin;
mod simple;
mod slow;
mod snip;
#[cfg(feature = "gate-input")]
mod stands;
mod starts;
mod stop;
mod vault;
mod voice;

use keyxtend::boot::Boot;
use keyxtend::drain;
use keyxtend::log::open;
use kx_kernel::KernelSettings;
use kx_module_api::ModuleId;
use kx_module_api::ModuleState::{Active, Pending};
use kx_module_api::ports::{FaceAction, KeyId};
use kx_platform::ships::MODULES;
use kx_ui::{Request, Wake};
use rig::{Rig, char_key, watch};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

/// The home row's first letter key: `a` in English, `q` in French.
const A_KEY: u16 = 0x1E;
/// What JSON says for nothing.
const NULL: &str = "null";

/// The modules the app ships, in the order it adds them: every module it knows, then the UI.
fn shipped_ids() -> Vec<ModuleId> {
    [&MODULES[..], &[kx_ui::ID]].concat()
}

/// The folder `cargo xtask words` writes the packs to: `xtask/words.toml`'s `[text] out`, under the workspace root.
fn words_out() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = std::fs::read_to_string(root.join("xtask/words.toml")).unwrap();
    let manifest: toml::Table = manifest.parse().unwrap();
    root.join(manifest["text"]["out"].as_str().unwrap())
}

#[test]
fn every_module_starts_types_and_stops_when_the_user_quits() {
    let rig = Rig::new();
    let mut boot = rig.load();
    assert!(
        shipped_ids()
            .iter()
            .all(|&id| boot.kernel.state(id) == Some(Pending))
    );
    boot.start().unwrap();
    assert!(
        shipped_ids()
            .iter()
            .all(|&id| boot.kernel.state(id) == Some(Active))
    );
    let wakes = watch(&boot.hub);
    let tap = FaceAction::Tap {
        id: KeyId::new(char_key(A_KEY)),
        back: false,
    };
    let _ = boot.hub.act(tap);
    assert!(!rig.injector.strokes().is_empty(), "it typed");
    let Boot {
        kernel,
        hub,
        requests,
        heard,
        ..
    } = boot;
    let thread = drain::spawn(kernel, Arc::clone(&hub), requests, None, None).unwrap();
    assert!(hub.quit(), "the tray's Quit reaches the kernel's thread");
    thread.join().unwrap();
    assert!(wakes.lock().unwrap().contains(&Wake::End), "the UI ends");
    assert_eq!(hub.board_json(), NULL, "the ui module let the face go");
    assert!(!hub.quit(), "the queue ended with Quit");
    drop(heard);
}

#[test]
fn the_hub_hears_what_the_kernel_says_while_it_loads() {
    let rig = Rig::new();
    std::fs::write(rig.files().settings, "[kernel\nbroken").unwrap();
    let boot = rig.load();
    let notices = boot.hub.take_notices();
    assert_eq!(notices.len(), 1, "the damaged file's notice");
    assert!(!notices[0].retry, "it names no module to try again");
    assert!(
        rig.files().broken.exists(),
        "the damaged file was set aside"
    );
}

#[test]
fn a_refused_try_again_is_logged_and_quit_still_ends_the_ui() {
    let rig = Rig::new();
    // So no question wakes the banner on its own thread.
    std::fs::write(rig.files().settings, "[news]\nlook = \"off\"\n").unwrap();
    let mut boot = rig.load();
    boot.start().unwrap();
    let wakes = watch(&boot.hub);
    let settings = KernelSettings {
        log_level: "warn".to_owned(),
        log_max_mb: 1,
        ..KernelSettings::from_defaults().unwrap()
    };
    let files = rig.files();
    let log = open(&settings, &files).unwrap();
    let (send, requests) = mpsc::channel();
    send.send(Request::Retry(kx_mod_keyboard::ID)).unwrap();
    send.send(Request::Quit).unwrap();
    drop(send);
    let hub = Arc::clone(&boot.hub);
    tracing::dispatcher::with_default(&log.dispatch, || {
        drain::drain(boot.kernel, &hub, &requests, None, None);
    });
    let text = std::fs::read_to_string(&files.log).unwrap();
    assert!(text.contains("try again was refused"), "{text}");
    assert!(text.contains("keyboard"), "it names the module: {text}");
    // The mouse, scroll, power and prediction modules' states come from their own threads, at start and at stop, with
    // the overlay's, keys', scroll's and chip lane's wakes.
    let own = |w: &&Wake| !matches!(w, Wake::Assist | Wake::Keys | Wake::Scroll | Wake::Words);
    let seen: Vec<Wake> = wakes.lock().unwrap().iter().filter(own).copied().collect();
    let order = [Wake::Settings, Wake::End];
    assert_eq!(seen, order, "the modules stop, then the UI ends");
    let last = wakes.lock().unwrap().last().copied();
    assert_eq!(
        last,
        Some(Wake::End),
        "the mouse, scroll, power and prediction modules told their stops first"
    );
    assert_eq!(hub.board_json(), NULL, "Quit stopped the modules");
}
