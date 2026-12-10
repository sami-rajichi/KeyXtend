// The give-back after a window goes (ADR-0023): once the watched window is gone, the freed memory goes back after the
// owner's `[ui]` delay (`interval`), unless it is made again first, so closes never stack.
import QtQuick

Timer {
    id: give

    // The Ui object that gives the memory back, and whether the watched window is there now: made, or shown if kept.
    required property var ui
    property bool made: false
    // A window kept while hidden, which drops Qt's cached graphics first if it still hides; null for none.
    property var kept: null

    onMadeChanged: {
        if (made)
            stop();
        else
            restart();
    }
    onTriggered: {
        stop();
        if (kept && !kept.visible)
            kept.releaseResources();
        ui.giveBack();
    }
}
