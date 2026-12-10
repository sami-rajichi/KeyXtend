// A switch's shortcut example (mock-up .combo, .kc.b2.kk): its lead word, then the platform's chord as small keycaps,
// each its icon if it has one and its short name, a plus between them. It only shows, fading with a row that cannot
// act; readers hear it as one text.
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: ch

    // The look, the fonts and icons, the hub's example, whether its words are Arabic, and whether its row can act.
    required property var lk
    required property var res
    required property var chord
    required property bool ar
    required property bool can

    readonly property var c: lk.shape.settings.controls
    readonly property var k: c.chord_px
    readonly property var p: lk.palette
    readonly property real scale: ar ? lk.look.arabic_scale : 1
    // Dolch's sculpted caps lift the legend to their lighter top's middle, as a key's.
    readonly property real lift: lk.look.cap.kind === names.caps.skirt ? lk.look.cap.legend_lift_px : 0
    readonly property SetNames names: SetNames {}

    spacing: c.combo_px[1]
    opacity: can ? 1 : lk.shape.panel.off_share
    Accessible.role: Accessible.StaticText
    Accessible.name: chord.said

    Word {
        text: ch.chord.lead
        size: ch.c.combo_px[2] * ch.scale
        color: ch.p.pop_muted
    }
    Repeater {
        model: ch.chord.caps
        delegate: Row {
            id: part
            required property var modelData
            required property int index
            spacing: ch.c.combo_px[1]
            Word {
                visible: part.index > 0
                text: ch.chord.plus
                size: ch.c.combo_px[2]
                color: ch.p.pop_muted
            }
            // Left to right in every language, the keyboard's own cap (ADR-0020).
            KeyCap {
                width: Math.max(ch.k[1], Math.ceil(face.implicitWidth + 2 * ch.k[2]))
                height: ch.k[0]
                lk: ch.lk
                s: 1
                topColour: ch.p.key
                skirt: ch.p.skirt ? ch.p.skirt.key : ch.p.key
                pressed: false
                hovered: false
                Row {
                    id: face
                    anchors.centerIn: parent
                    anchors.verticalCenterOffset: -ch.lift
                    spacing: part.modelData.icon ? ch.k[3] : 0
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !!part.modelData.icon
                        icon: part.modelData.icon || ""
                        base: ch.res.icons
                        ext: ch.res.ext
                        px: ch.k[5]
                        tint: ch.p.legend
                    }
                    Word {
                        text: part.modelData.label
                        size: ch.k[4]
                        weight: ch.lk.look.legend_weight
                        color: ch.p.legend
                    }
                }
            }
        }
    }

    // A word of the example; readers skip it, as they hear the example whole.
    component Word: LongLabel {
        required property real size
        property int weight: Font.Normal
        anchors.verticalCenter: parent.verticalCenter
        font.family: ch.res.fam.ui
        font.pixelSize: size
        font.weight: weight
    }
}
