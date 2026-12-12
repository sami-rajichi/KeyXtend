// The room the dictation bar keeps, in whole Qt units: its widest, and its tallest form, laid out with the bar's own
// parts in both scripts (VoiceRoomScript): a key row over a card's warning, a text over a hint, or a note over its
// acts, each warning and hint as many lines as the look's `room_lines` gives. The Voice panel sits by it, so the bar
// never moves the panel, and a switch to or from Arabic never changes it.
import QtQuick

Item {
    id: room

    // The bar, whose look, fonts and size it reads.
    required property var host

    readonly property var lk: host.lk
    // The lines the look's room holds of a warning and of a hint, and the lines a text shows.
    readonly property var lines: lk.look.room_lines
    readonly property int texts: lk.shape.voice.text_lines
    // A button's height, which a row's buttons and a note's acts take.
    readonly property real button: lk.shape.clip.button_px[0] * host.s
    // The widest the bar grows, as a text, a note or a warning widens it, and its tallest form in either script.
    readonly property int w: Math.ceil(host.broad)
    readonly property int h: Math.ceil(Math.max(warned, texted, noted))
    readonly property real warned: rowOf(button) + Math.max(latin.warned, arabic.warned)
    readonly property real texted: rowOf(Math.max(button, latin.texted, arabic.texted))
    readonly property real noted: rowOf(Math.max(button, latin.noted, arabic.noted)) + actsUnder(button)

    visible: false

    // The bar's row around parts `need` tall: at least a key row, with the bar's padding.
    function rowOf(need) {
        return Math.max(host.cap.bar_px * host.s, need + 2 * host.pad);
    }
    // What a note's acts `tall` add under the row.
    function actsUnder(tall) {
        return tall + host.pad;
    }
    // `n` lines of one space each, which lay out as tall as any line in the same font.
    function filled(n) {
        return Array(n).fill(" ").join("\n");
    }

    VoiceRoomScript {
        id: latin
        host: room.host
        room: room
        ar: false
    }
    VoiceRoomScript {
        id: arabic
        host: room.host
        room: room
        ar: true
    }
}
