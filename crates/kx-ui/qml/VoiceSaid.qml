// A sentence in parts (ADR-0022): a part that keeps its own order, such as a path or a service's own words, is drawn
// apart from the words around it, from the right in Arabic. On a single line that part gives way, cut in the middle.
pragma ComponentBehavior: Bound
import QtQuick

Flow {
    id: said

    // The panel window, whose font and direction it takes.
    required property var host
    // Its parts (`[{text, own}]`), their size, weight and colour, and whether they stay on a single line.
    property var parts: []
    property real px: 0
    property int weight: Font.Normal
    property color ink: "transparent"
    property bool single: false

    // What its words leave for its own part on a single line.
    readonly property real spare: {
        let w = width;
        for (let i = 0; i < all.count; i++) {
            const it = all.itemAt(i);
            if (it && !it.modelData.own)
                w -= it.implicitWidth;
        }
        return Math.max(0, Math.floor(w));
    }

    layoutDirection: host.ar ? Qt.RightToLeft : Qt.LeftToRight

    Repeater {
        id: all
        model: said.parts
        delegate: Label {
            required property var modelData
            readonly property bool cuts: said.single && modelData.own
            width: Math.min(implicitWidth, cuts ? said.spare : said.width)
            text: modelData.text
            elide: cuts ? Text.ElideMiddle : Text.ElideNone
            wrapMode: said.single ? Text.NoWrap : Text.Wrap
            horizontalAlignment: said.host.ar ? Text.AlignRight : Text.AlignLeft
            font.family: said.host.res.fam.ui
            font.pixelSize: said.px
            font.weight: said.weight
            color: said.ink
        }
    }
}
