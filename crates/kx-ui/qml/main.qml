// The app's root: the hub's Ui, Keyboard, QuickFill, Voice, Snip and Settings objects under the app's windows; once the
// UI has ended it leaves Qt's loop with the success code. It exits rather than quits, as a quit first closes every
// window and stops when one refuses, which the Settings window does.
import QtQuick
import KeyXtend.Ui

App {
    ui: Ui {}
    keyboard: Keyboard {}
    fill: QuickFill {}
    voice: Voice {}
    snip: Snip {}
    settings: Settings {}
    onDone: Qt.exit(0)
}
