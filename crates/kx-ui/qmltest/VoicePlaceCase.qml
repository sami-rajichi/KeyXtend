// What the Voice panel's place tests share: a rig of the keyboard window, a stand-in Voice object placing the bar, the
// bar and the panel, opened at the hub's spot, and checks that the bar settled and that the panel kept its place.
import QtQuick
import QtTest
import "../qml"
import "voicekit.js" as Kit
import "pointer.js" as Pointer
import "fixtures/voice.js" as Voice

VoiceCase {
    id: kase

    // The keyboard's top in Qt units, and where the hub puts the bar for each place, in physical pixels: above it.
    readonly property real kbTop: 240
    readonly property var spots: ({ above: { x: 100, y: 100 }, bottom: { x: 100, y: 500 }, top: { x: 100, y: 10 } })

    // The keyboard window, a stand-in Voice object placing the bar above it, the bar and the panel made while `shown`
    // holds a view, made and torn down together as the app's windows are. A window's place and size read back at once
    // but are told later, so `told` keeps the bar's box as its window last told it, before the panel hears it.
    property Component rigC: Component {
        Item {
            id: rig
            property var shown: null
            property var told: []
            readonly property alias win: board
            readonly property alias voice: stub
            readonly property alias bar: strip
            readonly property var panel: panels.item
            function tell() {
                told = [strip.x, strip.y, strip.width, strip.height];
            }
            Connections {
                target: strip
                function onXChanged() {
                    rig.tell();
                }
                function onYChanged() {
                    rig.tell();
                }
                function onWidthChanged() {
                    rig.tell();
                }
                function onHeightChanged() {
                    rig.tell();
                }
            }
            KbWindow {
                id: board
                ui: FakeUi {}
                keyboard: FakeKeyboard {}
            }
            FakeVoice {
                id: stub
                spots: kase.spots
            }
            VoiceBar {
                id: strip
                voice: stub
                lk: board.lk
                res: board.res
                s: board.s
                ar: false
                box: () => board.spots.beside(NaN)[0]
                logical: (x, y) => board.spots.logical(x, y)
            }
            Loader {
                id: panels
                active: rig.shown !== null
                sourceComponent: VoicePanel {
                    win: board
                    bar: strip
                    view: rig.shown.panel
                    round: rig.shown.round
                }
            }
        }
    }

    // The last place the panel asked the hub for, as `{over, bar, w, h}`.
    function asked(voice) {
        const asks = voice.panelAsks;
        return asks.length > 0 ? asks[asks.length - 1] : null;
    }
    // A rig with the keyboard shown or not (`kb`), its top at `at.top` (`kbTop` by default), the bar on view `name` at
    // `at.place` with the hub's bar spots `at.spots` (the rig's by default), which follow the keyboard while
    // `at.follows`, and the panel open at the hub's `spot`, clear of the bar.
    function open(kb, name, spot, at) {
        const rig = createTemporaryObject(rigC, host);
        if (kb)
            showKeyboard(rig.win, at && at.top !== undefined ? at.top : kase.kbTop);
        Pointer.through([rig.bar]);
        rig.voice.panelSpot = spot;
        rig.voice.spots = Object.assign({}, kase.spots, at ? at.spots : {});
        rig.voice.follows = !!at && !!at.follows;
        rig.voice.page = Object.assign(JSON.parse(JSON.stringify(Voice.views.en[name])), at ? { place: at.place } : {});
        tryCompare(rig.bar, "visible", name !== "hidden", 2000, "the bar shows or not");
        rig.shown = Kit.view("en", "home");
        tryVerify(() => !!rig.panel && rig.panel.visible && rig.panel.pane.visible, 2000, "the panel and its shadow show");
        Pointer.through([rig.panel.pane]);
        tryVerify(() => rig.panel.pane.paged, 2000, "paged");
        // A frame drawn, so the panel's own layout has settled and placed it.
        waitForRendering(rig.panel.pane.contentItem);
        return rig;
    }
    // The panel's spot, size and fit.
    function held(panel) {
        return [panel.pane.x, panel.pane.y, panel.pane.width, panel.pane.height, panel.fit];
    }
    // The bar is hidden, or took height `h` (its own by default), sits where the hub's stand-in last put it, and its
    // window told that box, so the panel heard it.
    function settled(rig, h) {
        const [bar, voice] = [rig.bar, rig.voice];
        if (!bar.visible)
            return true;
        const ask = voice.asks[voice.asks.length - 1];
        const at = rig.win.spots.logical(voice.barSpot.x, voice.barSpot.y);
        const box = [Math.round(at.x), Math.round(at.y), Math.ceil(bar.span), h === undefined ? Math.ceil(bar.tall) : h];
        const now = [bar.x, bar.y, bar.width, bar.height];
        return ask.w === box[2] && ask.h === box[3] && box.every((v, i) => v === now[i] && v === rig.told[i]);
    }
    // The bar turns to view `name`: the panel keeps its spot, size and fit `was`, and the hub's `asks` stay as many.
    function keeps(rig, name, was, asks) {
        rig.voice.page = JSON.parse(JSON.stringify(Voice.views.en[name]));
        tryCompare(rig.bar, "mode", Voice.views.en[name].bar.state, 2000, name);
        verify(!rig.bar.visible || waitForPolish(rig.bar), name + ": laid out");
        tryVerify(() => settled(rig), 2000, name + ": the bar placed");
        compare(held(rig.panel), was, name + ": the panel keeps its spot, size and fit");
        compare(rig.voice.panelAsks.length, asks, name + ": never placed again");
    }
}
