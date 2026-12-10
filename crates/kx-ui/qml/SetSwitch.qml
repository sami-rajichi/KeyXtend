// A row's switch (mock-up .sw): its On or Off word, then Fluent's pill on flat caps, ET66's latching keycap with its
// light, or Dolch's square cap sliding in a well. A click flips it; readers hear the row's name and state.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: sw

    // The look, the fonts and icons, the row's view, whether it can act, and whether its word is Arabic.
    required property var lk
    required property var res
    required property var row
    required property bool can
    required property bool ar

    signal clicked

    readonly property var c: lk.shape.settings.controls
    readonly property var p: lk.palette
    readonly property var caps: names.caps
    readonly property SetNames names: SetNames {}
    readonly property bool on: row.on
    readonly property bool hot: can && area.containsMouse
    // The drawn switch, for the tests: the pill, the latch, or the well with its `knob`.
    readonly property Item track: shape.item

    implicitWidth: line.width
    implicitHeight: line.height
    enabled: can
    opacity: can ? 1 : lk.shape.panel.off_share
    Accessible.role: Accessible.Button
    Accessible.name: row.label
    Accessible.checkable: true
    Accessible.checked: on
    Accessible.onPressAction: if (sw.can) sw.clicked()

    Row {
        id: line
        anchors.verticalCenter: parent.verticalCenter
        spacing: sw.c.switch_px[2]
        // The word sits next to its track in every language (.st, text-align end).
        LongLabel {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(implicitWidth, sw.c.switch_px[0])
            text: sw.row.value
            horizontalAlignment: Text.AlignRight
            font.family: sw.res.fam.ui
            font.pixelSize: sw.c.switch_px[1] * (sw.ar ? sw.lk.look.arabic_scale : 1)
            color: sw.on ? sw.p.pop_ink : sw.p.pop_muted
        }
        Loader {
            id: shape
            anchors.verticalCenter: parent.verticalCenter
            sourceComponent: sw.lk.look.cap.kind === sw.caps.convex ? latchC : sw.lk.look.cap.kind === sw.caps.skirt ? pitC : pillC
        }
    }

    // Fluent's toggle (.trk, .kn): outlined while off, filled in the on colour with its knob at the end while on.
    Component {
        id: pillC
        Rectangle {
            readonly property var t: sw.c.track_px
            width: t[0]
            height: t[1]
            radius: height / 2
            color: sw.on ? sw.p.on : "transparent"
            border.width: t[2]
            border.color: sw.on ? sw.p.on : sw.p.pop_muted
            Hover {
                lk: sw.lk
                radius: parent.radius
                visible: sw.hot
            }
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                x: sw.on ? parent.width - width - parent.t[4] : parent.t[4]
                width: parent.t[3]
                height: width
                radius: width / 2
                color: sw.on ? sw.p.on_ink : sw.p.pop_muted
                Behavior on x {
                    Tween {
                        move: sw.lk.motion.moves.toggle
                    }
                }
            }
        }
    }
    // ET66's latching keycap: the keyboard's own cap, lit while on, with its light in the corner.
    Component {
        id: latchC
        KeyCap {
            width: sw.c.latch_px[0]
            height: sw.c.latch_px[1]
            lk: sw.lk
            s: 1
            topColour: sw.on ? sw.p.on : sw.p.key
            skirt: sw.p.skirt ? (sw.on ? sw.p.skirt.on : sw.p.skirt.key) : topColour
            pressed: area.pressed && sw.can
            hovered: sw.hot
            Rectangle {
                readonly property var led: sw.lk.shape.led
                x: parent.width - led.inset_px - width
                y: led.inset_px
                width: led.size_px
                height: width
                radius: width / 2
                color: sw.on ? sw.p.led_on : sw.p.led_off
            }
        }
    }
    // Dolch's switch: a square cap, its top over its skirt, sliding in an inset well of darker plate, lit in the on
    // colour; the cap casts its shadow and keeps an edge in the legend's ink, so it reads at 3:1 on either well.
    Component {
        id: pitC
        Rectangle {
            id: pit
            readonly property var t: sw.c.pit_px
            readonly property alias knob: knob
            readonly property color fill: sw.on ? sw.p.on : sw.lk.off_well
            width: t[0]
            height: t[1]
            radius: t[2]
            color: fill
            Inset {
                anchors.fill: parent
                layers: (sw.on ? sw.lk.look.settings.pit_on : sw.lk.look.settings.pit).filter(l => l.inset)
                cap: ({ kind: sw.caps.flat })
                topColour: pit.fill
                skirt: pit.fill
                radius: pit.radius
                s: 1
                pressed: false
                sink: 0
            }
            Hover {
                lk: sw.lk
                radius: parent.radius
                visible: sw.hot
            }
            Item {
                id: knob
                readonly property var t: pit.t
                anchors.verticalCenter: parent.verticalCenter
                x: sw.on ? pit.width - width - t[4] : t[4]
                width: t[3]
                height: width
                Repeater {
                    model: sw.lk.look.settings.knob.filter(l => !l.inset)
                    delegate: Shade {
                        required property var modelData
                        shadow: modelData
                        radius: knob.t[5]
                    }
                }
                Rectangle {
                    anchors.fill: parent
                    radius: knob.t[5]
                    color: sw.p.skirt ? sw.p.skirt.key : sw.p.key
                }
                Rectangle {
                    anchors.fill: parent
                    anchors.bottomMargin: knob.t[6]
                    radius: knob.t[5]
                    color: sw.p.key
                }
                Rectangle {
                    anchors.fill: parent
                    radius: knob.t[5]
                    color: "transparent"
                    border.width: sw.lk.shape.line.px
                    border.color: sw.p.legend
                }
                Behavior on x {
                    Tween {
                        move: sw.lk.motion.moves.toggle
                    }
                }
            }
        }
    }
    // It acts at let-go, wherever the pointer went (ADR-0024).
    Act {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        onActed: if (sw.can) sw.clicked()
    }
}
