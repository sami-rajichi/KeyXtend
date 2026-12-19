// Keyboard parts (mock-up partsView): the four switches, each a short row as the pages draw a switch, then the preview,
// which follows them live. A switch's click asks the hub to flip that part.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: parts

    // The look, the fonts and icons, the hub's Keyboard parts view, whether its texts are Arabic, and the keyboard's
    // board (null while none shows).
    required property var lk
    required property var res
    required property var view
    required property bool ar
    property var board: null
    // The page's slot, the most a switch takes.
    property real slot: sh.row_px

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var sh: lk.shape.settings.preview
    readonly property real gap: lk.shape.settings.page.slot_px[1]
    readonly property SetNames names: SetNames {}
    // A switch's height: the short row's or the slot's, less while the preview needs the room, never under a slot's
    // least (P15); the preview then shrinks its miniature to what is left.
    readonly property int count: view.rows.length
    readonly property real rowH: Math.max(lk.shape.settings.page.slot_least_px, Math.min(sh.row_px, slot,
        (height - preview.need - count * gap) / Math.max(1, count)))

    Column {
        id: rows
        width: parent.width
        spacing: parts.gap
        Repeater {
            model: parts.view.rows
            delegate: SetRow {
                required property var modelData
                width: parent.width
                height: parts.rowH
                lk: parts.lk
                res: parts.res
                row: modelData
                ar: parts.ar
                onActed: (kind, owner, key, arg) => parts.acted(parts.names.acts.part, owner, key, arg)
            }
        }
    }
    SetPreview {
        id: preview
        y: rows.height + parts.gap
        width: parent.width
        height: parent.height - y
        lk: parts.lk
        res: parts.res
        view: parts.view.preview
        ar: parts.ar
        board: parts.board
    }
}
