// The clipboard panel's side of the stand-in Ui object, which FakeUi builds on, with the log of every call QML makes:
// the panel's view as the hub writes it, its clicks, Open folder and the give-back after it closes.
import QtQuick

FakeSelUi {
    // Every call so far, as `name` or `name args`.
    property var calls: []
    // The clipboard panel's view as the hub writes it, null while closed; setting it sends `clipChanged`.
    property var clipView: null
    // The round each clipboard click named, oldest first.
    property var clipRounds: []

    // The clipboard panel shows a new view or closes: read `clip` again.
    signal clipChanged

    onClipViewChanged: clipChanged()

    function note(call) {
        calls = calls.concat([call]);
    }
    // The view, a click on it, noted as `clipAct kind arg` with its round kept, Open folder, and the give-back.
    function clip() {
        return JSON.stringify(clipView);
    }
    function clipAct(kind, arg, round) {
        clipRounds = clipRounds.concat([round]);
        note("clipAct " + kind + " " + arg);
    }
    function openFolder() {
        note("openFolder");
    }
    function giveBack() {
        note("giveBack");
    }
}
