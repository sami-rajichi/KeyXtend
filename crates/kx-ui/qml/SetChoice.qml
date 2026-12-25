// A row's set of choices (mock-up .seg, .k4): keycaps side by side, the chosen one lit or each chip or flag lit while
// ticked, or Native's sunken selector. A value no choice matches shows Custom before them and is kept (edge 3).
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: ch

    // The look, the fonts and icons, the row's view, whether it can act, whether its texts are Arabic, whether each
    // choice ticks on its own (chips and flags) rather than one being picked, the icons by choice id, and whether the
    // set is the flat caps' sunken selector.
    required property var lk
    required property var res
    required property var row
    required property bool can
    required property bool ar
    property bool many: false
    property var icons: ({})
    property bool sunk: false
    // The width it may take; where its icons and words do not fit in it, the words stand alone.
    property real most: Infinity

    // The choice at `at` was clicked.
    signal picked(int at)

    readonly property var c: lk.shape.settings.controls
    readonly property var sg: c.segment_px
    readonly property var sel: c.selector_px
    readonly property bool crowded: row.choices.length >= c.crowd
    readonly property bool plain: across() + 2 * set.pad > most

    // How wide the keys are with their icons and words.
    function across() {
        let sum = -keys.spacing;
        for (let i = 0; i < keys.children.length; i++)
            if (keys.children[i].wide !== undefined)
                sum += keys.children[i].wide + keys.spacing;
        return sum;
    }

    spacing: sg[3]

    // Custom, while the value matches no choice; the hub names it in the value.
    LongLabel {
        anchors.verticalCenter: parent.verticalCenter
        visible: ch.row.custom && ch.row.value !== ""
        text: ch.row.value
        font.family: ch.res.fam.ui
        font.pixelSize: ch.sg[4] * (ch.ar ? ch.lk.look.arabic_scale : 1)
        color: ch.lk.palette.pop_muted
        Accessible.ignored: !visible
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
    // The set (.seg), one group named after its row; Native's sits sunk in the chips' colour, and dims as one.
    Rectangle {
        id: set
        readonly property real pad: ch.sunk ? ch.sel[0] : 0
        anchors.verticalCenter: parent.verticalCenter
        width: keys.width + 2 * pad
        height: keys.height + 2 * pad
        radius: ch.lk.look.key_radius_px + (ch.sunk ? ch.sel[2] : 0)
        color: ch.sunk ? ch.lk.palette.chip_bg : "transparent"
        opacity: ch.can || !ch.sunk ? 1 : ch.lk.shape.panel.off_share
        Accessible.role: Accessible.Grouping
        Accessible.name: ch.row.label
        Row {
            id: keys
            x: set.pad
            y: set.pad
            spacing: ch.sunk ? ch.sel[1] : ch.sg[3]
            Repeater {
                model: ch.row.choices
                delegate: SetKey {
                    required property var modelData
                    required property int index
                    width: implicitWidth
                    height: ch.sg[0]
                    lk: ch.lk
                    res: ch.res
                    icon: ch.icons[modelData.id] || ""
                    iconed: !ch.plain
                    text: modelData.label
                    iconPx: ch.sg[5]
                    textPx: ch.sg[4]
                    pad: ch.crowded ? ch.sg[2] : ch.sg[1]
                    gap: ch.sg[3]
                    ar: ch.ar
                    lit: modelData.on
                    can: ch.can
                    sunk: ch.sunk
                    role: ch.many ? Accessible.CheckBox : Accessible.RadioButton
                    checkable: true
                    onClicked: ch.picked(index)
                }
            }
        }
    }
}
