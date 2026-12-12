// The Voice panel with its shadow (design "The gear and the Voice panel"): a list panel fitted as every one is
// (PanelGlow), but placed by the hub by the spot the dictation bar takes at its widest and tallest, whether or not it
// shows, so a dictation never moves it (owner); owned by neither, so it stays while the keyboard hides. It asks the
// scroll pad to page it at the guard's pace until that holds.
pragma ComponentBehavior: Bound
import QtQuick

PanelGlow {
    id: panel

    // The dictation bar, whose Voice object it sends clicks to and whose room it keeps, and the round of its view.
    required property Window bar
    required property int round
    // The bar's place, which its Options row sets; a new one moves the bar's room, so the panel is placed again.
    readonly property string barPlace: bar.view ? bar.view.place : ""

    // A press landed on the panel, which closes the tray menu.
    signal touched

    // Where a `w` by `h` panel goes in Qt units, with its fit, as the hub places it by the keyboard and the bar's room.
    function spotFor(w, h) {
        const room = bar.room;
        const p = JSON.parse(bar.voice.panelAt(win.spots.beside(NaN)[0], room.w, room.h, w, h));
        return p ? Object.assign(win.spots.logical(p.x, p.y), { fit: p.fit }) : null;
    }
    // A last guard: a bar grown past its room moves the panel off it as the hub says, its size kept, never off the work
    // area or over the keyboard; it never moves back until the panel is placed again.
    function clear() {
        if (!bar.visible)
            return;
        const p = JSON.parse(bar.voice.panelOff(win.spots.beside(NaN)[0], boxOf(bar), boxOf(pane)));
        if (p)
            pane.y = win.spots.logical(p.x, p.y).y;
    }
    // Window `w`'s box in physical pixels (JSON).
    function boxOf(w) {
        const a = win.spots.physical(w.x, w.y);
        return JSON.stringify({ x: a.x, y: a.y, w: w.width * a.dpr, h: w.height * a.dpr });
    }

    transientParent: null
    pane: pop
    wide: win.lk.shape.voice.panel_px
    spot: (w, h) => panel.spotFor(w, h)
    // Once the loop's turn is done, so a bar that follows the same keyboard change has taken its new spot.
    onPlaced: Qt.callLater(clear)
    onBarPlaceChanged: place(true)

    VoiceBox {
        id: pop
        ui: panel.win.ui
        voice: panel.bar.voice
        lk: panel.win.lk
        res: panel.win.res
        s: panel.win.s * panel.fit
        view: panel.view
        round: panel.round
        rows: panel.win.cfg.pageRows
        ar: !!panel.win.tongue.rtl
        aimed: !!panel.win.st.aimed
        onAiming: panel.win.redraw(panel.win.keyboard.aimPanel())
        onTouched: panel.touched()
        onRescaled: panel.rescaled()
        onUnitChanged: panel.relaid()
        Component.onCompleted: panel.start()
    }
    // The bar showing, growing or hiding never places it again; only one grown past its room pushes it off.
    Connections {
        target: panel.bar
        function onXChanged() {
            panel.clear();
        }
        function onYChanged() {
            panel.clear();
        }
        function onWidthChanged() {
            panel.clear();
        }
        function onHeightChanged() {
            panel.clear();
        }
        function onVisibleChanged() {
            panel.clear();
        }
    }
    // Placed again as the keyboard shows or hides, or the bar's room changes with the keyboard's size or look;
    // PanelGlow follows the keyboard's moves and the display scale.
    Connections {
        target: panel.win
        function onVisibleChanged() {
            panel.place(true);
        }
    }
    Connections {
        target: panel.bar.room
        function onWChanged() {
            panel.place(true);
        }
        function onHChanged() {
            panel.place(true);
        }
    }
    // The guard marks only the keyboard window's own panels, so this one asks again at the guard's pace.
    Timer {
        interval: panel.win.cfg.guardDelayMs
        repeat: true
        running: pop.visible && !pop.paged
        onTriggered: pop.mark()
    }
}
