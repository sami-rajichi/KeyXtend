// The column heads over Compare's table and its Summary (mock-up .pr.head): the model's above the names, past the tick
// box on rows that have one, with what the line under each name holds beneath it, then each number's above its column,
// small and muted, as the rows lay them out.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: heads

    // The list, whose view, look and fonts it takes, and whether its rows start with a tick box.
    required property var list
    property bool ticks: true

    readonly property var host: list.host
    readonly property var lk: host.lk
    readonly property real s: host.s
    readonly property var pn: lk.shape.panel
    readonly property var titles: list.sheet.head || []
    readonly property real gap: pn.row_gap_px * s

    height: visible ? Math.max(first.height, cols.height) + 2 * pn.row_pad_px * s : 0

    Column {
        id: first
        x: heads.pn.row_px[2] * heads.s + (heads.ticks ? heads.lk.shape.clip.tick_px[0] * heads.s + heads.gap : 0)
        width: cols.x - x - heads.gap
        anchors.verticalCenter: parent.verticalCenter
        Head {
            width: parent.width
            text: heads.titles[0] || ""
            horizontalAlignment: heads.host.ar ? Text.AlignRight : Text.AlignLeft
        }
        Head {
            visible: !!heads.list.sheet.under
            width: parent.width
            text: heads.list.sheet.under || ""
            horizontalAlignment: heads.host.ar ? Text.AlignRight : Text.AlignLeft
        }
    }
    Row {
        id: cols
        anchors.right: parent.right
        anchors.rightMargin: heads.pn.row_px[2] * heads.s
        anchors.verticalCenter: parent.verticalCenter
        spacing: heads.gap
        Repeater {
            model: heads.titles.slice(1)
            delegate: Head {
                required property var modelData
                width: heads.lk.shape.voice.col_px * heads.s
                text: modelData
                horizontalAlignment: Text.AlignHCenter
            }
        }
    }

    // One head, in the hint size and the page count's weight.
    component Head: Label {
        elide: Text.ElideRight
        font.family: heads.host.res.fam.ui
        font.pixelSize: heads.pn.hint_px[0] * heads.s * (heads.host.ar ? heads.lk.look.arabic_scale : 1)
        font.weight: heads.pn.count_weight
        color: heads.lk.palette.pop_muted
        Accessible.ignored: !visible
        Accessible.role: Accessible.ColumnHeader
        Accessible.name: text
    }
}
