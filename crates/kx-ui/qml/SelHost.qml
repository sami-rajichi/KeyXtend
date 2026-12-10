// The selection strip (SelStrip), made at the first strip the hub shows and kept for the app's life (P13 memory); the
// strip reads the hub itself once made.
pragma ComponentBehavior: Bound
import QtQuick

Loader {
    id: host

    // The app (App), whose Ui object, keyboard window, windows and aside the strip follows.
    required property var app
    readonly property SelNames names: SelNames {}

    // Reads the hub's strip: one that shows makes the window (`SelNames.shows`).
    function look() {
        if (names.shows(JSON.parse(app.ui.sel())))
            active = true;
    }

    active: false
    sourceComponent: SelStrip {
        app: host.app
        hush: host.app.aside.hidden
    }
    // A root made again while a strip shows, as after a lost graphics device, makes it at once.
    Component.onCompleted: look()

    Connections {
        target: host.app.ui
        enabled: !host.active
        function onSelChanged() {
            host.look();
        }
    }
}
