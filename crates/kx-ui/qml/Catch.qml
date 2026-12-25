// Covers one screen while the keyboard moves or resizes, so the second click never reaches another app.
import QtQuick
import "floats.js" as Floats

Window {
    id: c

    // The screen it covers, from `Qt.application.screens`, its UI Automation id, and what a screen reader hears.
    required property var area
    required property string uid
    required property string name

    // The second click.
    signal picked

    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus | Floats.free
    title: c.name
    // The smallest alpha Windows counts as painted, one step of a colour's 255.
    readonly property real leastAlpha: 1 / 255
    color: paint(pad.GraphicsInfo.api)
    visible: false
    screen: area
    // One pixel short at the top only: a window covering a whole screen looks full-screen, and Windows drops the taskbar.
    x: area.virtualX
    y: area.virtualY + 1
    width: area.width
    height: area.height - 1

    // Its colour where Qt draws with `api`: see-through, with the least alpha where no graphics card draws, as Windows
    // then hands a window only the clicks on what it painted.
    function paint(api) {
        return Qt.rgba(0, 0, 0, api === GraphicsInfo.Software ? leastAlpha : 0);
    }

    // It acts at let-go, wherever the pointer went (ADR-0024); a double click's second click ends nothing more.
    Act {
        id: pad
        anchors.fill: parent
        doubles: false
        Accessible.role: Accessible.Button
        Accessible.name: c.name
        Accessible.id: c.uid
        Accessible.onPressAction: c.picked()
        onActed: c.picked()
    }
}
