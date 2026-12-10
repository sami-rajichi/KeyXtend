// Where keys reach the Settings window: a key from `SetNames.keys` with no text field focused acts on nothing and brings
// up the footer's click-only note until the next click anywhere, a page change or the window's close.
pragma ComponentBehavior: Bound
import QtQuick

FocusScope {
    id: keys

    // The window's view; a change of its page ends the note.
    required property var view
    // The click-only note shows.
    property bool shown: false

    readonly property SetNames names: SetNames {}
    // The page shown: its section, Advanced, sub-page and page number.
    readonly property string spot: view ? [view.section, view.advanced, view.sub ? view.sub.id : "", view.page].join() : ""

    // Whether a text field holds the focus, so the keys are its own.
    function typing() {
        const item = Window.activeFocusItem;
        return item instanceof TextInput || item instanceof TextEdit;
    }

    focus: true
    onSpotChanged: shown = false
    Keys.onPressed: event => {
        if (keys.typing() || keys.names.keys.indexOf(event.key) < 0)
            return;
        keys.shown = true;
        event.accepted = true;
    }

    // Over the window's parts, a press anywhere ends the note; it takes no grab, so the press still reaches its control.
    Item {
        anchors.fill: parent
        z: 1
        PointHandler {
            acceptedButtons: Qt.AllButtons
            onActiveChanged: if (active)
                keys.shown = false
        }
    }
}
