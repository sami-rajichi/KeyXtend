// What the app's windows do on the Ui object's wakes: Quit hides the tray icon and ends the root, a second copy's Show
// opens the keyboard, tray clicks open or close the menu, a new look or settings draws the tray picture again, and the
// pointer overlay's state is read.
import QtQuick

Connections {
    // The app's root, whose Ui object, menu, tray picture and overlay reader these reach.
    required property var app

    target: app.ui
    function onQuitAsked() {
        app.menu.shut();
        app.ui.trayHide();
        app.done();
    }
    function onShowAsked() {
        app.open();
    }
    function onTrayClicked(x, y) {
        app.menu.toggle(x, y);
    }
    function onTrayAway() {
        app.menu.away();
    }
    function onLookChanged() {
        Qt.callLater(app.trayPicture.draw);
    }
    function onSettingsChanged() {
        Qt.callLater(app.trayPicture.draw);
    }
    function onAssistChanged() {
        app.assistRead.woke();
    }
}
