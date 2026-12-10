// A list sub-page's row (mock-up .lrow, .tile, .ck): a tick box on the apps open now, the tile with the item's own
// picture or the theme's icon, its name and the line under it, then Remove where it shows; Arabic flips the words only.
// A row that ticks is one button readers hear as ticked or not, and a dim one cannot act.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: it

    // The look, the fonts and icons, and whether the texts are Arabic.
    required property var lk
    required property var res
    required property bool ar
    // Its name and the line under it, its theme icon or its own picture's URL, and its name for readers.
    property string name: ""
    property string sub: ""
    property string icon: ""
    property string picture: ""
    property string label: name
    // A click ticks it, it is ticked, and it can act.
    property bool tickable: false
    property bool ticked: false
    property bool can: true
    // Remove (.rm) shows at its end, with its word; readers hear it by the row's label.
    property bool removable: false
    property string removeWord: ""
    // Marks a list row for the tests, and its fill.
    readonly property bool item: true
    readonly property color fill: ticked ? p.pop_sel : p.pop_bg

    signal clicked
    signal removed

    readonly property var l: lk.shape.settings.lists
    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    // A ticked row's words take the selection's ink.
    readonly property color ink: ticked ? lk.sel_ink : p.pop_ink

    // The mock-up's height, unless the list gives a shorter one; the box, tile and Remove keep within it.
    height: l.row_px[0]
    enabled: can
    opacity: can ? 1 : lk.shape.panel.off_share
    Accessible.role: tickable ? Accessible.CheckBox : Accessible.Grouping
    Accessible.name: tickable ? label : name
    Accessible.checkable: tickable
    Accessible.checked: ticked
    Accessible.onPressAction: if (it.tickable && it.can) it.clicked()

    Rectangle {
        anchors.fill: parent
        radius: it.lk.look.key_radius_px
        color: it.fill
        Hover {
            lk: it.lk
            radius: parent.radius
            visible: it.tickable && it.can && area.containsMouse
            tint: area.pressed ? it.p.press : it.p.hover
        }
    }
    Row {
        id: line
        x: it.l.row_px[2]
        // Centred exactly, not to the pixel as an anchor does, so shrunk words fill the row without running past it.
        y: (it.height - height) / 2
        spacing: it.l.row_px[3]
        // The tick box (.ck): its ring, filled with its check once ticked.
        Rectangle {
            visible: it.tickable
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(it.l.tick_px[0], it.height)
            height: width
            radius: it.l.tick_px[1]
            border.width: it.l.tick_px[2]
            border.color: it.ticked ? it.p.badge_bg : it.p.ring
            color: it.ticked ? it.p.badge_bg : "transparent"
            Icon {
                anchors.centerIn: parent
                visible: it.ticked
                icon: it.lk.icons.settings.lists.ticked
                base: it.res.icons
                ext: it.res.ext
                px: it.l.tick_px[3]
                tint: it.p.badge_ink
            }
        }
        // The tile (.tile): the item's own picture, else the theme's icon.
        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            width: it.l.tile_px[0]
            height: Math.min(it.l.tile_px[1], it.height)
            radius: it.l.tile_px[2]
            color: it.p.pop_hover
            Image {
                anchors.centerIn: parent
                visible: it.picture !== ""
                source: it.picture
                width: it.l.tile_px[3]
                height: width
                sourceSize.width: width
                sourceSize.height: height
                fillMode: Image.PreserveAspectFit
            }
            Icon {
                anchors.centerIn: parent
                visible: it.picture === ""
                icon: it.icon
                base: it.res.icons
                ext: it.res.ext
                px: it.l.tile_px[3]
                tint: it.lk.sel_ink
            }
        }
        // The name and the line under it; each reads in its own direction, Arabic from the right. A row shorter than
        // both lines shrinks them to fit, as SetCard's texts do, keeping their width.
        Column {
            readonly property real room: Math.max(0, it.width - 2 * line.x - it.l.tile_px[0] - line.spacing
                - (it.tickable ? it.l.tick_px[0] + line.spacing : 0) - (tail.visible ? tail.width + line.spacing : 0))
            y: (line.height - height) / 2
            width: scale > 0 ? room / scale : 0
            scale: implicitHeight > it.height ? Math.max(0, it.height) / implicitHeight : 1
            transformOrigin: Item.Left
            spacing: it.pg.label_px[2]
            LongLabel {
                width: parent.width
                text: it.name
                elide: Text.ElideRight
                font.family: it.res.fam.ui
                font.pixelSize: it.pg.label_px[0] * it.wordScale
                font.weight: it.pg.label_weight
                color: it.ink
            }
            LongLabel {
                width: parent.width
                visible: it.sub !== ""
                text: it.sub
                elide: Text.ElideRight
                font.family: it.res.fam.ui
                font.pixelSize: it.pg.label_px[1] * it.wordScale
                color: it.ticked ? it.ink : it.p.pop_muted
            }
        }
    }
    SetKey {
        id: tail
        visible: it.removable
        anchors.right: parent.right
        anchors.rightMargin: it.l.row_px[2]
        anchors.verticalCenter: parent.verticalCenter
        width: visible ? implicitWidth : 0
        height: Math.min(it.l.remove_px[0], it.height)
        lk: it.lk
        res: it.res
        danger: true
        icon: it.lk.icons.settings.lists.remove
        text: it.removeWord
        name: it.label
        pad: it.l.remove_px[1]
        padEnd: it.l.remove_px[2]
        gap: it.l.remove_px[3]
        textPx: it.l.remove_px[4]
        iconPx: it.l.remove_px[5]
        ar: it.ar
        onClicked: it.removed()
    }
    // A row that ticks acts at let-go (ADR-0024).
    Act {
        id: area
        anchors.fill: parent
        visible: it.tickable
        hoverEnabled: true
        onActed: if (it.can) it.clicked()
    }
}
