// Snip's windows (SnipApp), made at a view that shows any of them and freed once a view rests (P13 memory); their
// freed memory goes back `[ui] snip_give_back_ms` later (ADR-0023). Each capture window shields itself as it is made, so
// a view reaches them only once all are made (ADR-0056).
pragma ComponentBehavior: Bound
import QtQuick

Loader {
    id: host

    // The app (App), whose Ui and Snip objects, keyboard window, keyboard and aside the windows follow.
    required property var app
    // A view showed something, so the windows are made, until one rests.
    property bool asked: false
    readonly property SnipNames names: SnipNames {}
    // The wait before the give-back: the next snip stops it, so snips never stack give-backs.
    readonly property alias give: giving

    // Reads the view: one that shows any window asks for them all (`SnipNames.shows`).
    function look() {
        asked = names.shows(JSON.parse(app.snip.view()));
    }
    // The windows go once the last view they read rests (`SnipNames.rests`); they read none while Qt frees them.
    function drop() {
        if (!item || !names.rests(item.view))
            return;
        item.live = false;
        asked = false;
    }

    active: asked && !!app.face.lk
    sourceComponent: SnipApp {
        snip: host.app.snip
        lk: host.app.face.lk
        res: host.app.face.res
        tipMs: host.app.face.cfg.tipMs
        tips: host.app.face.cfg.tips
        aim: () => host.app.face.redraw(host.app.keyboard.aimSnip())
        win: host.app.face
        hush: host.app.aside.hidden
        // A view at rest frees them on the loop's next pass, once the read that brought it has returned.
        onViewChanged: if (host.names.rests(view)) Qt.callLater(host.drop)
        // The editor comes back on top once the system's dialog closes, so a guard run puts the keyboard over it again.
        onLowChanged: if (!low) host.app.face.guardQuiet()
        onLanded: host.app.face.guardQuiet()
    }
    onLoaded: item.read()
    // Windows made again mid-snip, as after a lost graphics device, show it at once.
    Component.onCompleted: if (app.snip) look()

    GiveBack {
        id: giving
        ui: host.app.ui
        interval: host.app.face.cfg ? host.app.face.cfg.snipGiveBackMs : 0
        made: !!host.item
    }
    Connections {
        target: host.app.snip
        enabled: !host.asked
        function onViewChanged() {
            host.look();
        }
    }
}
