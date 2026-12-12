// The dictation bar's lead (design/voice-bar.css .vbar): Cancel, then the status and the language while it listens or
// writes, or the mark before a text or a note, at the bar's start in every language.
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: lead

    // The bar it leads, whose buttons, state, padding and lift it reads.
    required property var host

    x: host.pad
    anchors.verticalCenter: parent.verticalCenter
    anchors.verticalCenterOffset: -host.lift
    spacing: host.gap
    layoutDirection: Qt.LeftToRight
    Repeater {
        model: lead.host.front
        delegate: VoiceBarButton {
            host: lead.host
        }
    }
    VoiceStatus {
        visible: lead.host.listens || lead.host.writes
        anchors.verticalCenter: parent.verticalCenter
        host: lead.host
    }
    VoiceSlot {
        visible: lead.host.wide
        anchors.verticalCenter: parent.verticalCenter
        host: lead.host
    }
}
