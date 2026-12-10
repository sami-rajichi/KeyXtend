// A Settings page's footer action (mock-up .abtn): a keycap with its icon and word, at the footer's height.
import QtQuick

SetKey {
    readonly property var ac: lk.shape.settings.tiles.action_px

    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
    width: implicitWidth
    height: ac[0]
    pad: ac[1]
    padEnd: ac[2]
    gap: ac[3]
    textPx: ac[4]
    iconPx: ac[5]
}
