// Tells the Ui object, once, that the start is over (ADR-0118): the keyboard or its bubble drew its first frame, or
// neither shows. No other window counts, as the tray's picture draws long before the keys do.
import QtQuick

QtObject {
    id: first

    // The app, whose keyboard, bubble and Ui object it reaches.
    required property var app
    // It told, so no handler runs on a later frame.
    property bool told: false

    property Connections face: Connections {
        target: first.app.face
        enabled: !first.told
        function onFrameSwapped() {
            first.tell();
        }
    }
    property Connections bubble: Connections {
        target: first.app.bubble
        enabled: !first.told
        function onFrameSwapped() {
            first.tell();
        }
    }

    function tell() {
        if (told)
            return;
        told = true;
        app.ui.drew();
    }
}
