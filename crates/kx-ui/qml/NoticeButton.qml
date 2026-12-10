// A notice banner's button (mock-up .btn): the main one is ink on the panel, the other a ghost on the hover tint. It
// acts at let-go, wherever the pointer went (ADR-0024).
import QtQuick

Rectangle {
    id: b

    // The look, the fonts, the keyboard size, its words, and whether it is a main button.
    required property var lk
    required property var res
    required property real s
    required property string text
    property bool main: false

    signal clicked

    readonly property var sh: lk.shape.notice
    readonly property color ink: main ? lk.palette.pop_bg : lk.sel_ink

    width: label.implicitWidth + 2 * sh.button_pad_px[1] * s
    height: label.implicitHeight + 2 * sh.button_pad_px[0] * s
    radius: sh.button_radius_px * s
    color: main ? lk.palette.pop_ink : lk.palette.pop_hover
    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: b.clicked()

    Hover {
        lk: b.lk
        radius: b.radius
        visible: area.containsMouse
    }
    Label {
        id: label
        anchors.centerIn: parent
        text: b.text
        font.family: b.res.fam.ui
        font.pixelSize: b.sh.button_px * b.s
        font.weight: b.sh.button_weight
        color: b.ink
    }
    Act {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        // The second click of a double click answers nothing, so a shaky click never skips the next notice.
        doubles: false
        onActed: b.clicked()
    }
}
