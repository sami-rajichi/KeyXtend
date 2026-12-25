// The tile at a row's start (mock-up .tile): an icon on the hover colour, as Features on or off and About show it.
import QtQuick

Rectangle {
    id: tile

    // The look, the fonts and icons, and its icon's name.
    required property var lk
    required property var res
    property string icon: ""

    readonly property var size: lk.shape.settings.lists.tile_px

    width: size[0]
    height: size[1]
    radius: size[2]
    color: lk.palette.pop_hover

    Icon {
        anchors.centerIn: parent
        icon: tile.icon
        base: tile.res.icons
        ext: tile.res.ext
        px: tile.size[3]
        tint: tile.lk.sel_ink
    }
}
