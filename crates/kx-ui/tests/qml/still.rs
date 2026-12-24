//! A pointer that lies still on a window counts as gone, as on Wayland no word comes when it leaves: the hover ends,
//! the next move or click brings it back, and a held button keeps it. A window that does not ask for it keeps its hover.

use super::{load, timer};
use cxx::UniquePtr;
use cxx_qt_lib::{QByteArray, QGuiApplication, QUrl};
use kx_ui::{Still, point_at};

/// The window's title and side, and where it says it is loaded from.
const TITLE: &str = "still test";
const SIDE: i32 = 100;
const URL: &str = "qrc:/kx-ui-tests/still.qml";
/// Where the timer that ends a wait says it is loaded from.
const WAIT_URL: &str = "qrc:/kx-ui-tests/still-wait.qml";
/// How long the pointer lies still before it counts as gone, in ms.
const STILL_MS: u32 = 50;
/// How long a hover gets to end, and how long one must last to count as kept, in ms.
const LIMIT_MS: u32 = 5000;
const KEPT_MS: u32 = 5 * STILL_MS;
/// The codes the hover's end and the timer end Qt's loop with.
const LEFT: i32 = 7;
const HOVERS: i32 = 8;

/// A window all under one hover, whose end ends Qt's loop; `asks` for the end of a still pointer's hover, or not.
fn window(asks: bool) -> String {
    let asks = if asks {
        "property bool hoverEnds: true"
    } else {
        ""
    };
    format!(
        "import QtQuick\nWindow {{ title: \"{TITLE}\"; width: {SIDE}; height: {SIDE}; visible: true\n\
         flags: Qt.ToolTip | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus\n\
         {asks}\n\
         MouseArea {{ anchors.fill: parent; hoverEnabled: true\n\
         onContainsMouseChanged: if (!containsMouse) Qt.exit({LEFT}) }} }}\n"
    )
}

/// What the window is told of: a move, or the left button going down or up.
#[derive(Clone, Copy)]
enum Told {
    Move,
    Down,
    Up,
}

/// A step: what the pointer is, what the window is told and where, how long Qt's loop runs at most, and what must end it.
type Step = (&'static str, (Told, i32), u32, i32);

/// Tells the window of `told` at `x`, then runs Qt's loop for at most `ms`: what ended it.
fn after(
    app: &mut UniquePtr<QGuiApplication>,
    (told, x): (Told, i32),
    ms: u32,
) -> Result<Option<i32>, String> {
    let _wait = timer(ms, HOVERS, WAIT_URL, false)?;
    let click = !matches!(told, Told::Move);
    if !point_at(TITLE, x, SIDE / 2, click, matches!(told, Told::Down)) {
        return Err("the still test's window is not there".into());
    }
    Ok(app.as_mut().map(|a| a.exec()))
}

/// The hover of a still pointer ends, and comes back with the next move, or with a click where the pointer lay all along;
/// while the button is held it stays. In a window that does not ask for its end it stays too.
pub(crate) fn leaves(app: &mut UniquePtr<QGuiApplication>) -> Result<(), String> {
    let _still = Still::after(STILL_MS.into()).ok_or("nothing watches the pointer")?;
    let kept = [(
        "one on a window that keeps it",
        (Told::Move, 10),
        KEPT_MS,
        HOVERS,
    )];
    steps(app, false, &kept)?;
    let ends = [
        ("a still pointer", (Told::Move, 10), LIMIT_MS, LEFT),
        ("one that moved again", (Told::Move, 20), LIMIT_MS, LEFT),
        (
            "one that clicks, its button held",
            (Told::Down, 20),
            KEPT_MS,
            HOVERS,
        ),
        ("one whose button is up", (Told::Up, 20), LIMIT_MS, LEFT),
    ];
    steps(app, true, &ends)
}

/// Takes each of `steps` on a new window, which `asks` for the hover's end or not.
fn steps(app: &mut UniquePtr<QGuiApplication>, asks: bool, steps: &[Step]) -> Result<(), String> {
    let data = QByteArray::from(window(asks).as_str());
    let _window =
        load(|e| e.load_data(&data, &QUrl::from(URL))).ok_or("the still test did not load")?;
    for &(what, told, ms, due) in steps {
        let got = after(app, told, ms)?;
        if got != Some(due) {
            return Err(format!("{what}: the loop ended with {got:?}, not {due}"));
        }
    }
    Ok(())
}
