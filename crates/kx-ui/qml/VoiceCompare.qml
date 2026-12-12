// A row of Compare's table (mock-up results()): one tick and the model's name, its own text under it when there was no
// set text, then its words wrong, wait and memory, each in its column.
import QtQuick

VoiceRow {
    id: row

    tick: entry ? entry.tick : undefined
    name: entry ? entry.name : ""
    line: entry && entry.text ? entry.text : ""
    onClicked: host.send(host.names.acts.row, "", place)

    VoiceCells {
        row: row
    }
}
