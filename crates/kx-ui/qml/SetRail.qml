// The Settings window's rail (mock-up .rail, Layout A): one button per section from the view, each with its icon and
// name, the current one lit, all thirteen sharing the rail's height so it never scrolls. A click opens a section.
pragma ComponentBehavior: Bound
import QtQuick

Column {
    id: rail

    // The look, the fonts, the view's rail items and the window's height for them.
    required property var lk
    required property var res
    required property var items

    // A section's button was clicked, with its id.
    signal picked(string id)

    readonly property var sh: lk.shape.settings
    readonly property var p: lk.palette
    readonly property real slot: items.length > 0 ? (height - (items.length - 1) * spacing) / items.length : 0
    // Native lights its section's icon and a bar at its start in the ring's colour (.rk.on .i, .rk.on::after).
    readonly property bool fluent: names.fluent(lk)
    readonly property SetNames names: SetNames {}

    width: sh.rail_px[0]
    spacing: sh.rail_px[1]

    Repeater {
        model: rail.items
        delegate: Item {
            id: it
            required property var modelData
            readonly property bool checked: modelData.on
            readonly property bool hot: area.containsMouse
            // Text on the plate in the panels' ink, `WindowText` in high contrast; the lit and hover tints are
            // Highlight there, so their ink is the selection's.
            readonly property color ink: hot || checked ? rail.lk.sel_ink : rail.p.pop_ink
            // The lit bar, for the tests.
            readonly property alias bar: bar
            width: rail.width
            height: rail.slot
            Accessible.role: Accessible.Button
            Accessible.name: modelData.name
            Accessible.id: rail.res.uid(rail.names.ids.rail, modelData.id)
            Accessible.checkable: true
            Accessible.checked: checked
            Accessible.onPressAction: rail.picked(it.modelData.id)
            Rectangle {
                anchors.fill: parent
                radius: rail.lk.look.key_radius_px
                color: it.checked ? rail.p.pop_sel : "transparent"
                border.width: rail.lk.contrast && it.checked ? rail.lk.shape.line.px : 0
                border.color: rail.p.ring
            }
            Hover {
                lk: rail.lk
                radius: rail.lk.look.key_radius_px
                visible: it.hot
                tint: rail.p.pop_hover
            }
            Rectangle {
                id: bar
                anchors.verticalCenter: parent.verticalCenter
                visible: it.checked && rail.fluent
                width: rail.sh.rail_bar_px[0]
                height: rail.sh.rail_bar_px[1]
                radius: width / 2
                color: rail.p.ring
            }
            // The section's icon (.rk .i), muted unless lit, then its name; Native's lit icon takes the ring, as the
            // page's tile does.
            Icon {
                id: mark
                x: rail.sh.rail_px[2]
                anchors.verticalCenter: parent.verticalCenter
                icon: rail.lk.icons.settings.sections[it.modelData.icon] || ""
                base: rail.res.icons
                ext: rail.res.ext
                px: rail.sh.rail_icon_px[0]
                tint: it.checked && rail.fluent ? rail.p.ring : it.hot || it.checked ? it.ink : rail.p.legend_2_plate
            }
            LongLabel {
                anchors.left: mark.right
                anchors.leftMargin: rail.sh.rail_icon_px[1]
                anchors.right: parent.right
                anchors.rightMargin: rail.sh.rail_px[2]
                anchors.verticalCenter: parent.verticalCenter
                text: it.modelData.name
                elide: Text.ElideRight
                font.family: rail.res.fam.ui
                font.pixelSize: rail.sh.rail_text_px
                font.weight: it.checked ? rail.sh.title_weight : rail.lk.look.legend_weight
                color: it.ink
            }
            // It acts at let-go, wherever the pointer went (ADR-0024).
            Act {
                id: area
                anchors.fill: parent
                hoverEnabled: true
                onActed: rail.picked(it.modelData.id)
            }
        }
    }
}
