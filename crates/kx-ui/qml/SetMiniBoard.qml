// A theme's keyboard in miniature (mock-up .mkb, .mkr): its plate and rows of caps, Enter in the accent, built as the
// theme builds its keys (CapFace) in its own colours and corners, from tokens alone. A picture, so readers skip it.
pragma ComponentBehavior: Bound
import QtQuick

Rectangle {
    id: mb

    // The window's look, for the miniature's sizes, and the theme in one mode as its picture draws it
    // (`Settings.looks`).
    required property var lk
    required property var picture

    readonly property var cd: lk.shape.settings.cards
    readonly property var mp: cd.mini_px
    readonly property var corner: cd.mini_corner
    readonly property var pp: picture.palette
    readonly property var look: picture.look
    readonly property real keyRadius: Math.max(corner[2], look.key_radius_px * corner[1])
    readonly property real rowH: (height - 2 * mp[1] - (cd.mini_rows.length - 1) * mp[2]) / cd.mini_rows.length

    height: mp[0]
    radius: look.window_radius_px * corner[0]
    color: pp.plate

    Column {
        x: mb.mp[1]
        y: mb.mp[1]
        width: mb.width - 2 * x
        spacing: mb.mp[2]
        Repeater {
            model: mb.cd.mini_rows
            delegate: Row {
                id: line
                required property var modelData
                // The row's keys one by one, and the width of one key.
                readonly property var keys: modelData.reduce((all, k) => all.concat(Array(k.n).fill(k)), [])
                readonly property real unit: (width - (keys.length - 1) * spacing) / keys.reduce((s, k) => s + k.w, 0)
                width: mb.width - 2 * mb.mp[1]
                height: mb.rowH
                spacing: mb.mp[2]
                Repeater {
                    model: line.keys
                    delegate: CapFace {
                        required property var modelData
                        // The palette colour it takes, for the tests.
                        readonly property string fill: modelData.fill
                        width: modelData.w * line.unit
                        height: line.height
                        cap: mb.look.cap
                        topColour: mb.pp[fill]
                        skirt: mb.pp.skirt ? mb.pp.skirt[fill] : topColour
                        radius: mb.keyRadius
                        s: mb.cd.mini_cap
                        pressed: false
                        sink: 0
                    }
                }
            }
        }
    }
}
