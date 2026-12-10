// The Settings app tile (mock-up .appi): the gear on the theme's accent key, as the header shows it and as the window's
// taskbar icon is drawn from it at run time, so no picture file ships. Readers skip it; the window has the name.
import QtQuick

Rectangle {
    id: tile

    // The look, the icons folder and type, and the tile's side in Qt units.
    required property var lk
    required property var res
    required property real side

    readonly property var sh: lk.shape.settings

    width: side
    height: side
    // A key's corner, a little rounder (.appi: r-key + 2), at the tile's own scale.
    radius: (lk.look.key_radius_px + sh.app_px[1]) * side / sh.app_px[0]
    color: lk.palette.enter
    border.width: lk.contrast ? lk.shape.line.px : 0
    border.color: lk.palette.enter_ink
    Accessible.ignored: true

    Icon {
        anchors.centerIn: parent
        icon: tile.lk.icons.settings.app
        base: tile.res.icons
        ext: tile.res.ext
        px: tile.side * tile.sh.app_px[2] / tile.sh.app_px[0]
        tint: tile.lk.palette.enter_ink
    }
}
