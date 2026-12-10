// The space bar's text (mock-up .sp): the language, the joiner and the layout as the hub gives them, in a row that reads
// the keyboard text's way, so the language reads first with no bidi mark (ADR-0022); it rises in after a language change.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: sp

    // The key's face (KeyText): its look, language, fonts and size.
    required property Item host

    readonly property real px: host.lg.space_px[host.lang.cur.rtl ? 1 : 0] * host.s
    // The hub's pieces in reading order, each with its font, and the way the keyboard's text reads.
    readonly property var view: host.res.spaceView(host.lang.space)
    // The width the pieces may take: the bar less its pads (mock-up .sp padding).
    readonly property real room: Math.max(0, width - 2 * host.lg.space_pad_px * host.s)
    // The layout of the app in front.
    readonly property string cur: host.lang.cur.short
    // The cap clips while the text rises (mock-up .cap overflow).
    readonly property bool clips: words.running

    onCurChanged: words.play()

    Rise {
        id: words
        anchors.fill: parent
        move: sp.host.mv.legends
        from: sp.host.amt.rise * sp.px

        // The pieces, centred together; each elides in the room the pieces before it leave, so the row reads as one
        // text cut at the end and never spills into the pads.
        Row {
            id: names
            // The width the pieces before piece `at` take.
            function before(at) {
                let w = 0;
                for (let i = 0; i < children.length; i++)
                    if (children[i].index < at)
                        w += children[i].width;
                return w;
            }
            anchors.centerIn: parent
            layoutDirection: sp.view.rtl ? Qt.RightToLeft : Qt.LeftToRight

            Repeater {
                model: sp.view.pieces
                delegate: Legend {
                    required property var modelData
                    required property int index
                    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
                    width: Math.min(implicitWidth, Math.max(0, sp.room - names.before(index)))
                    // Qt draws a text with no width whole, so a piece with no room left hides.
                    visible: width > 0
                    elide: Text.ElideRight
                    fam: sp.host.res.fam
                    ar: modelData.ar
                    text: modelData.text
                    font.pixelSize: sp.host.lg.space_px[ar ? 1 : 0] * sp.host.s
                    color: sp.host.ink2
                }
            }
        }
    }
}
