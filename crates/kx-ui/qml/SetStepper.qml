// A row's stepper (mock-up .stp): minus, the value in its unit over its muted range in a well, and plus, as keycaps;
// a choice between chevrons reads the same with no range. A step past an end or a tie dims in its place.
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: st

    // The look, the fonts and icons, the row's view, whether it can act, whether its texts are Arabic, and the icons
    // of its two buttons: minus and plus, or the chevrons.
    required property var lk
    required property var res
    required property var row
    required property bool can
    required property bool ar
    property string less: lk.icons.settings.minus
    property string more: lk.icons.settings.plus

    // Minus (by -1) or plus (by 1) was clicked.
    signal stepped(int by)

    readonly property var c: lk.shape.settings.controls
    readonly property var p: lk.palette
    readonly property var ends: row.steps
    readonly property real scale: ar ? lk.look.arabic_scale : 1

    spacing: c.step_px[2]

    Step {
        icon: st.less
        name: st.ends.minus
        can: st.can && !st.ends.low
        onClicked: st.stepped(-1)
    }
    // The value's well (.val): the value, and its range under it when it has one. It grows with their ink, since the
    // marks of Arabic reach past their lines.
    Rectangle {
        id: well
        // How far the ink reaches over and under the words' middle, and how far it may.
        readonly property real over: words.height / 2 - valueInk.top
        readonly property real under: (range.visible ? rangeInk.bottom : valueInk.bottom) - words.height / 2
        readonly property real most: height / 2 - st.c.well_px[3]
        // Off the middle only as far as the ink asks for, by whole pixels so the letters stay sharp.
        readonly property int shift: Math.round(Math.max(0, over - most) - Math.max(0, under - most))
        anchors.verticalCenter: parent.verticalCenter
        width: Math.max(st.c.well_px[0], words.width + 2 * st.c.well_px[2])
        height: Math.max(st.c.well_px[1], Math.ceil(over + under + 2 * st.c.well_px[3]))
        radius: st.lk.look.key_radius_px
        color: st.p.pop_bg
        border.width: st.lk.shape.line.px
        border.color: st.p.pop_line
        // Readers hear it by its row's name, then its value (.val role status, aria-label).
        Accessible.role: Accessible.StaticText
        Accessible.name: st.row.label
        Accessible.description: st.row.value
        Column {
            id: words
            anchors.centerIn: parent
            anchors.verticalCenterOffset: well.shift
            LongLabel {
                id: value
                anchors.horizontalCenter: parent.horizontalCenter
                text: st.row.value
                font.family: st.res.fam.ui
                font.pixelSize: st.c.value_px[0] * st.scale
                font.weight: st.c.value_weight
                color: st.p.pop_ink
            }
            LongLabel {
                id: range
                anchors.horizontalCenter: parent.horizontalCenter
                visible: !!st.row.range
                text: st.row.range || ""
                font.family: st.res.fam.ui
                font.pixelSize: st.c.value_px[1] * st.scale
                color: st.p.pop_muted
                Accessible.ignored: !visible
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }
        }
        Ink {
            id: valueInk
            line: value
        }
        Ink {
            id: rangeInk
            line: range
        }
    }
    Step {
        icon: st.more
        name: st.ends.plus
        can: st.can && !st.ends.high
        onClicked: st.stepped(1)
    }

    // Where the ink of a line of the words starts and ends. Letters set apart have Qt count the marks too, though these
    // have no width of their own.
    component Ink: TextMetrics {
        required property Text line
        readonly property real top: line.y + line.baselineOffset + tightBoundingRect.y
        readonly property real bottom: top + tightBoundingRect.height
        text: line.text
        font.family: line.font.family
        font.pixelSize: line.font.pixelSize
        font.weight: line.font.weight
        font.hintingPreference: line.font.hintingPreference
        font.letterSpacing: st.lk.shape.line.px
    }
    // Minus or plus: a square keycap with its icon alone.
    component Step: SetKey {
        anchors.verticalCenter: parent.verticalCenter
        width: st.c.step_px[0]
        height: width
        lk: st.lk
        res: st.res
        iconPx: st.c.step_px[1]
    }
}
