// One script's forms for the dictation bar's room (VoiceBarRoom), laid out with the bar's own parts: a card's warning,
// a text in either script under a hint, and a note, the bar's words in this script's font and scale, as a keyboard in
// it draws them.
import QtQuick

Item {
    id: one

    // The bar, the room whose line counts, width and `filled` lines it takes, and whether this is the Arabic script.
    required property var host
    required property var room
    required property bool ar

    // The bar's fonts with this script's family for its own words, and the bar as a warning in it reads it.
    readonly property string family: ar ? host.res.fam.arabic : host.res.fam.latin
    readonly property var res: Object.assign({}, host.res, { fam: Object.assign({}, host.res.fam, { ui: family }) })
    readonly property var reader: ({
            lk: host.lk, res: res, s: host.s, ar: ar, pad: host.pad, cap: host.cap, p: host.p, warns: false, warning: ""
        })
    // How tall a warning, a text in the taller script under a hint, and a note stand.
    readonly property real warned: warn.implicitHeight
    readonly property real texted: Math.max(latin.implicitHeight, arabic.implicitHeight)
    readonly property real noted: note.implicitHeight

    visible: false

    VoiceWarn {
        id: warn
        host: one.reader
        width: one.room.w
        text: one.room.filled(one.room.lines[0])
    }
    VoiceNote {
        id: latin
        width: one.room.w
        lk: one.host.lk
        res: one.res
        s: one.host.s
        ar: one.ar
        text: one.room.filled(one.room.texts)
        line: one.room.filled(one.room.lines[1])
    }
    VoiceNote {
        id: arabic
        width: one.room.w
        lk: one.host.lk
        res: one.res
        s: one.host.s
        ar: one.ar
        arabic: true
        text: one.room.filled(one.room.texts)
        line: one.room.filled(one.room.lines[1])
    }
    VoiceNote {
        id: note
        width: one.room.w
        lk: one.host.lk
        res: one.res
        s: one.host.s
        ar: one.ar
        note: true
        text: one.room.filled(one.room.texts)
    }
}
