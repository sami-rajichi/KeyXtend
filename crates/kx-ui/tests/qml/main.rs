//! The QML module loads: the root file finds `KeyXtend.Ui`, its `Ui` object starts over the hub and follows the system
//! look, the tray icon gets the picture the root draws with the icon provider, and every bundled font loads from the
//! compiled-in resources (the tint test checks the icons); in debug builds, a pointer that lies still counts as gone
//! first, and the Snip editor, its close question and its panel wait for the first snip, then are each made, hidden,
//! after the shadow that owns it, before they first show; then a pointer rests on the keyboard and on the voice bar;
//! last, the Settings window shows with its icon and its own taskbar button, and the End ends Qt's loop after it. Qt
//! wants its app object on the main thread, so this binary runs without the test harness.

mod ended;
#[cfg(debug_assertions)]
mod rests;
#[cfg(debug_assertions)]
mod still;

use cxx::UniquePtr;
use cxx_qt_lib::{QByteArray, QGuiApplication, QQmlApplicationEngine, QUrl};
#[cfg(debug_assertions)]
use kx_module_api::Bus;
use kx_module_api::HostOs;
use kx_module_api::ports::{BASE_DPI, Point, Rect, Screen};
#[cfg(debug_assertions)]
use kx_module_api::ports::{SnipNote, SnipPage, SnipStage, SnipView};
use kx_platform::ui::SysLook;
use kx_platform_fake::{
    FakeBackdrop, FakeEscWatch, FakeMemory, FakeOpenApps, FakeReveal, FakeScreens, FakeSignIn,
    FakeSpeaker, FakeSystemLook, FakeTaskButton, FakeTray, FakeWindowGuard,
};
#[cfg(debug_assertions)]
use kx_test_support::host::FakeCore;
#[cfg(debug_assertions)]
use kx_ui::i18n::keys::{WINDOW_SNIP_ASK, WINDOW_SNIP_EDITOR, WINDOW_SNIP_PANEL};
use kx_ui::{ASSETS, Hub, MAIN_QML, UiPorts};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The fake tray's picture side.
const TRAY_PX: u32 = 16;

/// The hub and the fakes the test drives or reads.
struct Rig {
    hub: Arc<Hub>,
    look: Arc<FakeSystemLook>,
    tray: Arc<FakeTray>,
    task: Arc<FakeTaskButton>,
}

/// A hub over fresh fakes, as the app builds over the real adapters.
fn hub() -> Option<Rig> {
    let rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };
    let screen = Screen {
        rect,
        dpi: BASE_DPI,
        primary: true,
    };
    let look = Arc::new(FakeSystemLook::new());
    let tray = Arc::new(FakeTray::new(TRAY_PX));
    let task = Arc::new(FakeTaskButton::new());
    let ports = UiPorts {
        guard: Arc::new(FakeWindowGuard::new(0)),
        screens: Arc::new(FakeScreens::new(vec![screen], Point { x: 0, y: 0 })),
        look: look.clone(),
        backdrop: Arc::new(FakeBackdrop::new()),
        tray: tray.clone(),
        task: task.clone(),
        memory: Arc::new(FakeMemory::new()),
        speaker: Arc::new(FakeSpeaker::new()),
        reveal: Arc::new(FakeReveal::new()),
        esc: Arc::new(FakeEscWatch::new()),
        apps: Arc::new(FakeOpenApps::default()),
        sign_in: Arc::new(FakeSignIn::new()),
    };
    let (hub, _requests) = Hub::new(ports, HostOs::Windows).ok()?;
    Some(Rig {
        hub,
        look,
        tray,
        task,
    })
}

/// True when the hub draws the dark look, as it does once it follows a dark system.
fn dark(hub: &Hub) -> bool {
    let look: Option<serde_json::Value> = serde_json::from_str(&hub.look_json()).ok();
    look.is_some_and(|v| v["dark"] == true)
}

/// Where the asset check says it is loaded from; it imports only Qt's own modules.
const CHECK_URL: &str = "qrc:/kx-ui-tests/assets.qml";
/// Where the ticker says it is loaded from: it ends the event loop at each tick, so the test can look between ticks.
const TICK_URL: &str = "qrc:/kx-ui-tests/tick.qml";
/// How often a ticker ends the event loop, in ms.
const TICK_MS: u32 = 20;
/// How many ticks the tray picture may take, as `tryVerify` waits in the Qt Quick tests.
const TICKS: usize = 250;

/// Loads QML into an engine the caller keeps, with `load`; `None` when Qt could not make its object.
fn load(
    load: impl FnOnce(std::pin::Pin<&mut QQmlApplicationEngine>),
) -> Option<UniquePtr<QQmlApplicationEngine>> {
    let mut engine = QQmlApplicationEngine::new();
    let failed = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&failed);
    let mut e = engine.as_mut()?;
    e.as_mut()
        .on_object_creation_failed(move |_, _| seen.store(true, Ordering::SeqCst))
        .release();
    load(e);
    (!failed.load(Ordering::SeqCst)).then_some(engine)
}

/// A timer, loaded from `url`, that ends Qt's loop with `code` after `ms`, again each `ms` when `repeat`.
fn timer(
    ms: u32,
    code: i32,
    url: &str,
    repeat: bool,
) -> Result<UniquePtr<QQmlApplicationEngine>, String> {
    let qml = format!(
        "import QtQuick\nTimer {{ interval: {ms}; repeat: {repeat}; running: true; onTriggered: Qt.exit({code}) }}\n"
    );
    let data = QByteArray::from(qml.as_str());
    load(|e| e.load_data(&data, &QUrl::from(url))).ok_or_else(|| format!("{url} did not load"))
}

/// QML that loads every font `Ui.assets()` lists, warns about each one that fails, and exits with their count once
/// the event loop runs.
fn asset_check() -> String {
    format!(
        r#"import QtQuick
QtObject {{
    id: check
    readonly property var assets: {ASSETS}
    function loads(url) {{
        const o = Qt.createQmlObject("import QtQuick; FontLoader {{}}", check);
        o.source = url;
        return o.status === FontLoader.Ready;
    }}
    Component.onCompleted: {{
        const bad = assets.fonts.filter(u => !loads(u));
        bad.forEach(u => console.warn("did not load: " + u));
        Qt.callLater(() => Qt.exit(assets.fonts.length > 0 ? bad.length : 1));
    }}
}}
"#
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// Hands `hub` to the root QML, which runs with whole garbage collections, as in the app (ADR-0071).
fn ready(hub: &Arc<Hub>) -> Result<(), String> {
    if !kx_ui::install(Arc::clone(hub)) {
        return Err("a hub was installed already".into());
    }
    if !kx_ui::pin_gc() {
        return Err("the garbage collection variable was not set".into());
    }
    Ok(())
}

/// Loads the root over the hub, then checks the look, the assets and the tray picture; the error says what failed.
fn run() -> Result<(), String> {
    let Rig {
        hub,
        look,
        tray,
        task,
    } = hub().ok_or("the hub did not start")?;
    ready(&hub)?;
    let mut app = QGuiApplication::new();
    #[cfg(debug_assertions)]
    still::leaves(&mut app)?;
    let engine = load(|mut e| {
        kx_ui::serve_icons(e.as_mut());
        kx_ui::serve_clips(e.as_mut());
        kx_ui::serve_shadows(e.as_mut());
        e.load(&QUrl::from(MAIN_QML));
    })
    .ok_or_else(|| format!("{MAIN_QML} did not load"))?;
    look.set(SysLook {
        dark: true,
        ..SysLook::default()
    });
    if !dark(&hub) {
        return Err("the Ui object did not start following the system look".into());
    }
    check_assets(&mut app)?;
    check_tray(&mut app, &tray)?;
    check_made_ahead(&mut app, &hub)?;
    #[cfg(debug_assertions)]
    rests::in_the_app(&mut app, &hub)?;
    ended::after_settings(&mut app, &hub, &task)?;
    drop(engine);
    match task.dressed().len() {
        0 => Ok(()),
        left => Err(format!(
            "{left} taskbar buttons stayed after the windows went"
        )),
    }
}

/// Snip's windows wait for the first snip: no editor, question or panel at start, then a first snip that froze nothing
/// makes each with the shadow that owns it, both hidden, before they first show.
#[cfg(debug_assertions)]
fn check_made_ahead(app: &mut UniquePtr<QGuiApplication>, hub: &Arc<Hub>) -> Result<(), String> {
    let keys = [WINDOW_SNIP_EDITOR, WINDOW_SNIP_ASK, WINDOW_SNIP_PANEL];
    let titles = keys.map(|key| hub.i18n().text(key));
    if titles.iter().any(|t| kx_ui::titled_owner_made(t)) {
        return Err("Snip's windows were made before any snip".into());
    }
    let bus = Bus::new(Arc::new(FakeCore::default()));
    let _heard = hub.listen(&bus).map_err(|e| e.to_string())?;
    let froze_nothing = SnipPage {
        round: 1,
        frozen: Vec::new(),
        stage: SnipStage::Idle,
        ask: None,
        note: Some(SnipNote::FreezeFailed),
        panel: None,
        dialog: false,
    };
    bus.publish(&SnipView::new(froze_nothing))
        .map_err(|e| e.to_string())?;
    let _tick = timer(TICK_MS, 0, TICK_URL, true)?;
    for _ in 0..TICKS {
        if titles.iter().all(|t| kx_ui::titled_owner_made(t)) {
            return Ok(());
        }
        app.as_mut().map(|a| a.exec());
    }
    Err("the first snip did not make Snip's windows, each hidden after its shadow".into())
}

/// A release build has no probe to read the windows with, so it checks nothing here.
#[cfg(not(debug_assertions))]
fn check_made_ahead(_: &mut UniquePtr<QGuiApplication>, _: &Arc<Hub>) -> Result<(), String> {
    Ok(())
}

/// Runs the asset check to its end; an error when a font failed, or no font is bundled.
fn check_assets(app: &mut UniquePtr<QGuiApplication>) -> Result<(), String> {
    let data = QByteArray::from(asset_check().as_str());
    let _check = load(|e| e.load_data(&data, &QUrl::from(CHECK_URL)))
        .ok_or("the asset check did not load")?;
    if app.as_mut().map(|a| a.exec()) == Some(0) {
        Ok(())
    } else {
        Err("fonts did not load from the resources, or none is bundled".into())
    }
}

/// Runs the event loop tick by tick until the tray holds a picture, then checks its size and tooltip.
fn check_tray(app: &mut UniquePtr<QGuiApplication>, tray: &FakeTray) -> Result<(), String> {
    let _tick = timer(TICK_MS, 0, TICK_URL, true)?;
    for _ in 0..TICKS {
        if !tray.shown().is_empty() {
            break;
        }
        app.as_mut().map(|a| a.exec());
    }
    match tray.shown().first() {
        Some((picture, tip)) if picture.width() == TRAY_PX && !tip.is_empty() => Ok(()),
        Some((picture, _)) => Err(format!(
            "the tray picture is {} pixels wide, not {TRAY_PX}",
            picture.width()
        )),
        None => Err("the root drew no tray picture".into()),
    }
}
