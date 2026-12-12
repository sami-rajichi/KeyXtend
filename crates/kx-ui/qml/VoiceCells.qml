// The numbers at the end of a Compare table's row (mock-up results()): its words wrong, wait and memory, each centred
// in its column under the heads; Compare's results and its Summary share them.
pragma ComponentBehavior: Bound
import QtQuick

Repeater {
    id: cells

    // The row they end, whose entry, look and ink they take.
    required property VoiceRow row

    model: row.entry ? [row.entry.wrong, row.entry.wait, row.entry.memory] : []
    delegate: Label {
        required property var modelData
        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        width: cells.row.lk.shape.voice.col_px * cells.row.s
        text: modelData || ""
        horizontalAlignment: Text.AlignHCenter
        font.family: cells.row.res.fam.ui
        font.pixelSize: cells.row.pn.row_text_px[cells.row.host.ar ? 1 : 0] * cells.row.s
        color: cells.row.lit ? cells.row.lk.sel_ink : cells.row.p.pop_ink
        Accessible.ignored: !text
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
}
