// A row of Compare's Summary (Compare texts design, decision 3): the model's name with the texts it read under it, then
// its words wrong over them, its mean wait and largest memory, each in its column; it takes no tick or click.
import QtQuick

VoiceRow {
    id: row

    name: entry ? entry.name : ""
    line: entry ? entry.texts : ""
    takes: false

    VoiceCells {
        row: row
    }
}
