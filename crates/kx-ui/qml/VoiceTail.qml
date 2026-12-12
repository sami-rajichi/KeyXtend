// The dictation bar's tail (design/voice-bar.css .vbar): the timer while it listens, then the buttons, the gear before
// the last, at the bar's end in every language.
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: tail

    // The bar it ends, whose buttons, clock, padding and lift it reads.
    required property var host

    x: host.width - host.pad - width
    anchors.verticalCenter: parent.verticalCenter
    anchors.verticalCenterOffset: -host.lift
    spacing: host.gap
    layoutDirection: Qt.LeftToRight
    VoiceTimer {
        visible: tail.host.listens
        anchors.verticalCenter: parent.verticalCenter
        lk: tail.host.lk
        res: tail.host.res
        s: tail.host.s
        format: tail.host.view ? tail.host.view.words.timer : ""
        from: tail.host.field("elapsedMs", 0)
        at: tail.host.heardAt
        now: tail.host.now
    }
    Repeater {
        model: tail.host.back
        delegate: VoiceBarButton {
            host: tail.host
        }
    }
}
