// A Settings keycap (mock-up .kc.b2, .kc.on, .seg .kc): the keyboard's own cap, or a segment of Native's sunken
// selector, with an icon, a word or both. It dims in place when it cannot act and acts at let-go (ADR-0024).
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: k

    // The look, the fonts and icons, its icon and word (either may be empty), its name for readers, whether it can act
    // and whether it is lit.
    required property var lk
    required property var res
    property string icon: ""
    property string text: ""
    property string name: text
    property bool can: true
    property bool lit: false
    // A cap that removes something, in the danger key's colours (.kc.dng).
    property bool danger: false
    // Its icon's and word's sizes, the padding at its start and end, the gap between icon and word, and whether the
    // word is Arabic, which reads in its own font and size.
    property real iconPx: 0
    property real textPx: 0
    property real pad: 0
    property real padEnd: pad
    property real gap: 0
    property bool ar: false
    // Whether its word shows beside its icon; a narrow place shows the icon alone, and readers still hear its name.
    // Where the word tells more, that place shows the word alone (`iconed` off).
    property bool worded: true
    property bool iconed: true
    // Its reader role, whether readers hear it as ticked or not, and whether they hear it at all: a row that is one
    // button carries the name, so its keycap is skipped.
    property int role: Accessible.Button
    property bool checkable: false
    property bool heard: true
    // Its UI Automation id, which the gates find it by in any language; empty for none.
    property string uid: ""
    // A segment of Native's sunken selector, which dims with its set: clear at rest; lit, the card's colour with its
    // line and lift, a bold word and the ring's bar.
    property bool sunk: false
    // The segment's face and bar, for the tests.
    readonly property alias face: face
    readonly property alias bar: bar

    signal clicked

    readonly property var p: lk.palette
    readonly property var look: lk.look
    readonly property SetNames names: SetNames {}
    readonly property var sel: lk.shape.settings.controls.selector_px
    readonly property bool down: area.pressed && can
    // Dolch's sculpted caps lift the legend to their lighter top's middle, as a key's.
    readonly property real lift: !sunk && look.cap.kind === names.caps.skirt ? look.cap.legend_lift_px : 0
    // A pressed cap's ink in high contrast, else a lit segment's card ink, a lit cap's on ink or the legend.
    readonly property color ink: down && p.press_ink ? p.press_ink : lit && sunk ? p.pop_ink : lit ? p.on_ink
        : danger ? p.danger_ink : p.legend
    // Its word drawn, its icon drawn, and its width with both, which a narrow place weighs before it shows one alone.
    readonly property bool written: text !== "" && (worded || icon === "")
    readonly property bool marked: icon !== "" && (iconed || text === "")
    readonly property real wide: across(text !== "", icon !== "")

    implicitWidth: across(written, marked)
    enabled: can
    opacity: can || sunk ? 1 : lk.shape.panel.off_share
    Accessible.ignored: !heard
    Accessible.role: role
    Accessible.name: name
    Accessible.id: uid
    Accessible.checkable: checkable
    Accessible.checked: checkable && lit
    Accessible.onPressAction: if (k.can) k.clicked()

    // Its width with its paddings: its word when `w`, its icon when `i`.
    function across(w, i) {
        return Math.ceil((i ? iconPx : 0) + (w && i ? gap : 0) + (w ? word.implicitWidth : 0) + pad + padEnd);
    }

    KeyCap {
        id: cap
        anchors.fill: parent
        visible: !k.sunk
        lk: k.lk
        s: 1
        topColour: k.lit ? k.p.on : k.danger ? k.p.danger : k.p.key
        skirt: k.p.skirt ? (k.lit ? k.p.skirt.on : k.danger ? k.p.skirt.danger : k.p.skirt.key) : topColour
        pressed: k.down
        hovered: k.can && area.containsMouse
    }
    // The lit segment's lift off its well, under its face.
    Item {
        anchors.fill: parent
        visible: k.sunk && k.lit
        Repeater {
            model: k.look.settings.lift.filter(l => !l.inset)
            delegate: Shade {
                required property var modelData
                shadow: modelData
                radius: k.look.key_radius_px
            }
        }
    }
    // The segment's face: clear at rest; lit, the card's colour with its line.
    Rectangle {
        id: face
        anchors.fill: parent
        visible: k.sunk
        radius: k.look.key_radius_px
        color: k.lit ? k.p.pop_bg : "transparent"
        border.width: k.lit ? k.lk.shape.line.px : 0
        border.color: k.p.pop_line
        Hover {
            lk: k.lk
            radius: parent.radius
            visible: k.down || (k.can && area.containsMouse)
            tint: k.down ? k.p.press : k.p.hover
        }
        // The lit segment's bar, in the ring's colour.
        Rectangle {
            id: bar
            visible: k.lit
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: k.sel[5]
            width: k.sel[3]
            height: k.sel[4]
            radius: height / 2
            color: k.p.ring
        }
    }
    // Left to right in every language: Arabic flips the word only (ADR-0020); it rides the cap or the segment.
    Row {
        parent: k.sunk ? face : cap
        anchors.centerIn: parent
        anchors.horizontalCenterOffset: (k.pad - k.padEnd) / 2
        anchors.verticalCenterOffset: -k.lift
        spacing: k.marked && k.written ? k.gap : 0
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            visible: k.marked
            icon: k.icon
            base: k.res.icons
            ext: k.res.ext
            px: k.iconPx
            tint: k.ink
        }
        LongLabel {
            id: word
            anchors.verticalCenter: parent.verticalCenter
            visible: k.written
            text: k.text
            font.family: k.res.fam.ui
            font.pixelSize: k.textPx * (k.ar ? k.look.arabic_scale : 1)
            font.weight: k.sunk && k.lit ? k.lk.shape.settings.controls.selector_weight : k.look.legend_weight
            color: k.ink
        }
    }
    // It acts at let-go, wherever the pointer went (ADR-0024).
    Act {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        onActed: if (k.can) k.clicked()
    }
}
