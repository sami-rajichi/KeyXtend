// The Settings window, made at its first ask and kept: a close only hides it, as freeing it grew memory over many opens
// (ADR-0068). `[ui] settings_give_back_ms` after it hides, it drops Qt's cached graphics and the freed heap pages go
// back (ADR-0023); its scene stays for the next open.
pragma ComponentBehavior: Bound
import QtQuick

Loader {
    id: host

    // The hub's Settings and Keyboard objects, the Ui object that gives memory back, the look, the fonts and texts, the
    // settings QML reads (`Ui.settingsJson`) and the keyboard window it opens beside (null for none).
    required property var settings
    required property var keyboard
    required property var ui
    required property var lk
    required property var res
    required property var cfg
    property var near: null
    // The wait before the give-back: a reopen stops it and the next close starts it again, so closes never stack.
    readonly property alias give: giving

    // The gear key or the tray asks: the first ask makes the window, and each opens it or brings it forward (edges 8
    // and 9). A window that failed to build warns once, and the next ask builds again.
    function open() {
        if (!settings || !lk)
            return;
        active = true;
        if (item) {
            item.ask();
            return;
        }
        console.warn("the Settings window could not be made");
        active = false;
    }

    active: false
    sourceComponent: SettingsWindow {
        settings: host.settings
        keyboard: host.keyboard
        lk: host.lk
        res: host.res
        pollMs: host.cfg.pollMs
        pageRows: host.cfg.pageRows
        tips: host.cfg.tips
        near: host.near
    }

    GiveBack {
        id: giving
        ui: host.ui
        interval: host.cfg ? host.cfg.settingsGiveBackMs : 0
        // The kept window counts as gone while it hides; minimised, it still shows.
        made: !!host.item && host.item.visible
        kept: host.item
    }
    Connections {
        target: host.settings
        function onOpenAsked() {
            host.open();
        }
    }
}
