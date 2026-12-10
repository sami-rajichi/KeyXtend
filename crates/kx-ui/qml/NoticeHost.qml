// The notice banner (NoticeGlow), made at the hub's first notice and kept for the app's life (P13 memory). The banner
// takes every notice itself once made, and the hub wakes a new Ui object while one waits or shows, so none is lost.
pragma ComponentBehavior: Bound
import QtQuick

Loader {
    id: host

    // The app (App), whose Ui object, keyboard window, tray menu and aside the banner follows.
    required property var app

    active: false
    sourceComponent: NoticeGlow {
        app: host.app
        hush: host.app.aside.hidden
    }

    Connections {
        target: host.app.ui
        enabled: !host.active
        function onNoticesWaiting() {
            host.active = true;
        }
    }
}
