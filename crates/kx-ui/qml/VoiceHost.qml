// The dictation bar with the Voice panel (VoiceGlow), made at the first voice view that shows either and kept for the
// app's life (P13 memory). The bar starts from the last view read before, so its first listening still chimes.
pragma ComponentBehavior: Bound
import QtQuick

Loader {
    id: host

    // The app (App), whose Voice object, keyboard window, tray menu and aside the bar follows.
    required property var app
    // The last view read while nothing showed, null before any.
    property var before: null
    readonly property VoiceNames names: VoiceNames {}

    // Reads the hub's view: one that shows the bar or the panel makes them (`VoiceNames.shows`).
    function look() {
        const v = JSON.parse(app.voice.view());
        if (names.shows(v))
            active = true;
        else
            before = v;
    }

    active: false
    sourceComponent: VoiceGlow {
        app: host.app
        hush: host.app.aside.hidden
        before: host.before
    }
    // A root made again while the bar or the panel shows, as after a lost graphics device, makes them at once.
    Component.onCompleted: if (app.voice) look()

    Connections {
        target: host.app.voice
        enabled: !host.active
        function onViewChanged() {
            host.look();
        }
    }
}
