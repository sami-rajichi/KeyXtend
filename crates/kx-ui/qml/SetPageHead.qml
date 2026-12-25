// A Settings page's heading (mock-up .ph): Back on a deeper page, the section's tile, its name and the crumb, and
// Advanced at the end. Arabic reads each text from the right in its place, the parts in the language's order, as the
// header's line does (settings-scene.js rd()).
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: head

    // The look, the fonts and icons, and the window's view (null before the desk).
    required property var lk
    required property var res
    required property var view

    // A click asks the hub for Back or Advanced.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property bool ar: !!view && view.rtl
    // The Advanced page or a sub-page shows Back and its own name after the section's.
    readonly property bool deep: !!view && (view.advanced || !!view.sub)
    readonly property string crumb: !view ? "" : view.sub ? view.sub.name : view.advanced ? view.names.advanced : ""
    // The lit rail button, whose icon the tile shows, so both read one field.
    readonly property var lit: view ? view.rail.find(r => r.on) || null : null

    PageKey {
        id: back
        visible: head.deep
        icon: head.lk.icons.settings.back
        text: head.view ? head.view.names.back : ""
        onClicked: head.acted(head.names.acts.back, "", "", 0)
    }
    Rectangle {
        id: tile
        x: back.visible ? back.width + head.pg.head_px[2] : 0
        anchors.verticalCenter: parent.verticalCenter
        width: head.pg.tile_px[0]
        height: width
        radius: head.lk.look.key_radius_px
        color: head.p.pop_bg
        border.width: head.lk.shape.line.px
        border.color: head.p.pop_line
        Icon {
            anchors.centerIn: parent
            icon: head.lit ? head.lk.icons.settings.sections[head.lit.icon] || "" : ""
            base: head.res.icons
            ext: head.res.ext
            px: head.pg.tile_px[1]
            tint: head.p.ring
        }
    }
    // The name, then the crumb's chevron and words (.ph h2): one block after the tile, as wide as its parts, read
    // from the right inside it in Arabic; short of room, the crumb leaves the name half of it, each cut to fit.
    Item {
        id: line
        readonly property real gap: head.pg.heading_px[2]
        readonly property real crumbs: head.crumb ? 2 * gap + chev.width + sub.width : 0
        readonly property real room: (more.visible ? more.x - head.pg.head_px[2] : head.width) - x
        readonly property real words: room - (head.crumb ? 2 * gap + chev.width : 0)
        x: tile.x + tile.width + head.pg.head_px[2]
        width: Math.max(0, Math.min(name.implicitWidth + crumbs, room))
        height: parent.height
        LongLabel {
            id: name
            anchors.verticalCenter: parent.verticalCenter
            x: head.ar ? line.width - width : 0
            width: Math.max(0, Math.min(implicitWidth, line.width - line.crumbs))
            text: head.view ? head.view.title : ""
            elide: Text.ElideRight
            font.family: head.res.fam.ui
            font.pixelSize: head.pg.heading_px[0] * (head.ar ? head.lk.look.arabic_scale : 1)
            font.weight: head.pg.heading_weight
            color: head.p.pop_ink
        }
        Icon {
            id: chev
            anchors.verticalCenter: parent.verticalCenter
            visible: head.crumb !== ""
            x: head.ar ? name.x - line.gap - width : name.width + line.gap
            mirror: head.ar
            icon: head.lk.icons.settings.crumb
            base: head.res.icons
            ext: head.res.ext
            px: head.pg.heading_px[1]
            tint: head.p.legend_2_plate
        }
        LongLabel {
            id: sub
            anchors.verticalCenter: parent.verticalCenter
            visible: head.crumb !== ""
            x: head.ar ? chev.x - line.gap - width : chev.x + chev.width + line.gap
            width: Math.min(implicitWidth, Math.max(0, line.words - Math.min(name.implicitWidth, line.words / 2)))
            text: head.crumb
            elide: Text.ElideRight
            font.family: head.res.fam.ui
            font.pixelSize: head.pg.heading_px[1] * (head.ar ? head.lk.look.arabic_scale : 1)
            font.weight: head.pg.label_weight
            color: head.p.pop_ink
        }
    }
    PageKey {
        id: more
        anchors.right: parent.right
        visible: !!head.view && head.view.hasAdvanced && !head.deep
        icon: head.lk.icons.settings.advanced
        text: head.view ? head.view.names.advanced : ""
        uid: head.res.uid(head.names.ids.head, head.names.acts.advanced)
        onClicked: head.acted(head.names.acts.advanced, "", "", 0)
    }
    // Back or Advanced (.pbtn): a keycap with its icon and word.
    component PageKey: SetKey {
        anchors.verticalCenter: parent.verticalCenter
        width: implicitWidth
        height: head.pg.button_px[0]
        lk: head.lk
        res: head.res
        pad: head.pg.button_px[1]
        padEnd: head.pg.button_px[2]
        gap: head.pg.button_px[3]
        textPx: head.pg.button_px[4]
        iconPx: head.pg.button_px[5]
        ar: head.ar
    }
}
