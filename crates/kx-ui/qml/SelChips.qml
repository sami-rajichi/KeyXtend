// The selection strip (design 4, "Keycaps"): the keyboard's own keycaps on its plate, by the selected text where the
// hub places it, with a keycap's tip after a hover and Translate's badge past the plate's corner into clear room.
// It pops in, shows a clicked keycap's tick for a moment, then fades; it never takes focus.
pragma ComponentBehavior: Bound
import QtQuick
import "floats.js" as Floats

Window {
    id: strip

    // Its hovers only show, so a pointer that rests ends them (cpp/still.h).
    readonly property bool hoverEnds: true

    // The app's Ui object, the look, fonts and icons, the keyboard's size and key row height, whether the keyboard
    // speaks Arabic, our windows' boxes to keep clear of (`clear()`, physical pixels) and Qt units for a physical spot.
    required property var ui
    required property var lk
    required property var res
    required property real s
    required property real row
    required property bool ar
    required property var clear
    required property var logical
    // Lifts our shown window titled as given alone in front of our others, as a shown tip asks.
    required property var lift
    // How long the pointer rests on a keycap before its tip shows, and whether tips show at all, Translate's too.
    property int tipMs: 0
    required property bool tips

    // The strip as the hub writes it, or null while none shows. Its keycaps and reader name stay as last shown while it
    // hides, so no keycap reads a strip that is gone and the window keeps its title.
    property var view: null
    property var chips: []
    property string name: ""
    // What a keycap past the end of a shorter strip reads until it goes, and what in the hub's strip shows one.
    readonly property var none: ({ id: "", word: "", done: "", badge: "", tip: "" })
    readonly property SelNames names: SelNames {}

    // The strip shows (true) or hides (false); its shadow follows.
    signal showing(bool on)
    // A press landed on the strip, which closes the tray menu; the press still reaches the keycap.
    signal touched

    // The plate whose pop, fade and rise the shadow follows, and the tick's timer, for the tests.
    readonly property alias body: body
    readonly property alias done: done
    readonly property var sh: lk.shape.chips
    readonly property var mv: lk.motion.moves
    readonly property real pad: sh.pad_px * s
    // The plate's size in whole units, the same with or without a badge.
    readonly property real plateW: Math.ceil(caps.width + 2 * pad)
    readonly property real plateH: Math.ceil(row + 2 * pad)
    // The clear room above and after the plate that Translate's badge reaches into, as its keycap tells it, in whole
    // units (mock-up .tbadge).
    readonly property real over: {
        const reach = Array.from(caps.children).reduce((r, k) => Math.max(r, k.reach || 0), 0);
        return Math.max(0, Math.ceil(reach - pad));
    }
    // The plate in the window, which the shadow follows.
    readonly property rect plate: Qt.rect(0, over, plateW, plateH)
    // No keycap is ticked, so a click still acts.
    readonly property bool live: !!view && view.acted === null

    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus | Floats.free
    title: name
    color: "transparent"
    visible: false
    // Whole units, as a window's size is whole.
    width: rescale.keep(plateW + over)
    height: rescale.keep(plateH + over)

    // Keeps the size above across display scale changes, and the place by the text on a new scale.
    Rescale {
        id: rescale
        onRatioChanged: Qt.callLater(strip.follow)
    }

    Connections {
        target: strip.ui
        function onSelChanged() {
            strip.read();
        }
        // A new `[ui] language` wakes the settings, not the strip.
        function onSettingsChanged() {
            strip.read();
        }
    }
    // The first read waits for the loop's next pass, so a strip shows only once its maker has made it (SelHost).
    Component.onCompleted: Qt.callLater(read)
    onWidthChanged: Qt.callLater(follow)
    onHeightChanged: Qt.callLater(follow)

    // Reads the hub's strip: a new round pops in, the same one is measured again, and a tick shows for its time.
    function read() {
        const next = JSON.parse(ui.sel());
        if (!names.shows(next)) {
            view = null;
            shut();
            return;
        }
        const fresh = !view || view.round !== next.round;
        view = next;
        chips = next.chips;
        name = next.name;
        if (fresh || !visible)
            open();
        else
            follow();
        // A ticked strip with no room has already ended its round.
        if (view && view.acted !== null && !done.running && !fade.running)
            done.restart();
    }
    // Places the strip by its text and pops it in; nothing shows where the hub finds no room.
    function open() {
        fade.stop();
        done.stop();
        if (row <= 0 || !place())
            return drop();
        body.opacity = 1;
        body.y = 0;
        body.scale = 1;
        showing(true);
        visible = true;
        if (mv.chips.ms > 0)
            pop.restart();
    }
    // Places the strip again, as its size, the keyboard or a panel changed; one that found no room tries again, and
    // one whose key row went, as the keyboard module stopped, goes as with no room.
    function follow() {
        if (!view)
            return;
        if (!visible) {
            if (live)
                open();
            return;
        }
        if (row <= 0 || !place())
            drop();
    }
    // No room: a live strip hides until there is room again, and a ticked one ends its round with the hub.
    function drop() {
        if (live)
            shut();
        else
            gone();
    }
    // Asks the hub where the strip goes for its size in physical pixels, scaled once by its screen's scale, and the
    // keyboard's size, which the gap from the text grows with.
    function place() {
        caps.forceLayout();
        const sc = view.scale;
        const p = JSON.parse(ui.selAt(view.round, width * sc, height * sc, s, JSON.stringify(clear())));
        if (!p)
            return false;
        const at = logical(p.x, p.y);
        x = Math.round(at.x);
        y = Math.round(at.y);
        return true;
    }
    // The tick's time is up: the strip fades with its shadow, or goes at once with reduced motion.
    function fadeOut() {
        done.stop();
        if (mv.chips_fade.ms > 0)
            fade.restart();
        else
            gone();
    }
    // The ticked strip went: the hub forgets its round.
    function gone() {
        const round = view ? view.round : -1;
        view = null;
        shut();
        ui.selFaded(round);
    }
    function shut() {
        tooltip.hint("", null);
        pop.stop();
        fade.stop();
        done.stop();
        if (!visible)
            return;
        visible = false;
        showing(false);
    }

    Timer {
        id: done
        interval: strip.lk.motion.shows.chips_done
        onTriggered: strip.fadeOut()
    }

    // The plate below and before the badge's room, which stays clear; the plate itself pops, fades and rises.
    Item {
        x: strip.plate.x
        y: strip.plate.y
        width: strip.plate.width
        height: strip.plate.height

        Rectangle {
            id: body
            width: parent.width
            height: parent.height
            radius: strip.lk.look.window_radius_px
            color: strip.lk.palette.plate
            border.width: strip.lk.contrast ? strip.lk.shape.line.px : 0
            border.color: strip.lk.palette.pop_line
            Accessible.role: Accessible.ToolBar
            Accessible.name: strip.name

            // Copy, Cut, Paste, Translate from left to right in every language (ADR-0020).
            Row {
                id: caps
                x: strip.pad
                y: strip.pad
                layoutDirection: Qt.LeftToRight
                Repeater {
                    model: strip.chips.length
                    delegate: SelKey {
                        required property int index
                        chip: strip.chips[index] || strip.none
                        acted: !!strip.view && strip.view.acted === chip.id
                        live: strip.live
                        icons: !!strip.view && strip.view.icons
                        words: !!strip.view && strip.view.words
                        lk: strip.lk
                        res: strip.res
                        s: strip.s
                        row: strip.row
                        ar: strip.ar
                        onHit: strip.ui.selAct(strip.view.round, chip.id)
                        onTip: (name, at) => tooltip.hint(name, at)
                    }
                }
            }
            PressWatch {
                onTouched: strip.touched()
            }
        }
    }

    Tip {
        id: tooltip
        transientParent: strip
        lk: strip.lk
        res: strip.res
        ms: strip.tipMs
        shows: strip.tips
        lift: strip.lift
    }

    // It pops in (popIn), and once its tick has shown it fades and rises with its shadow (.chips.go).
    PopIn {
        id: pop
        target: body
        move: strip.mv.chips
        amount: strip.lk.motion.amount
    }
    ParallelAnimation {
        id: fade
        onFinished: strip.gone()
        Tween {
            target: body
            property: "opacity"
            to: 0
            move: strip.mv.chips_fade
        }
        Tween {
            target: body
            property: "y"
            to: -strip.lk.motion.amount.fade_rise_px * strip.s
            move: strip.mv.chips_fade
        }
    }
}
