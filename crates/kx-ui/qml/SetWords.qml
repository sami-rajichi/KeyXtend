// A row's words (mock-up .lb): its label over its hint or note, each cut to the lines its slot holds, so the words never
// leave the row (P15); the row hears whether both stand whole (ADR-0119). Both read from the right in Arabic, in place.
pragma ComponentBehavior: Bound
import QtQuick

Column {
    id: w

    // The look, the fonts and icons, whether the texts are Arabic, and the height the words keep in.
    required property var lk
    required property var res
    required property bool ar
    required property real slot
    // The label and the line under it, their colours, and the label's size and weight, a row's unless given.
    property string label: ""
    property string said: ""
    property color ink: lk.palette.pop_ink
    property color dim: lk.palette.pop_muted
    property real labelPx: pg.label_px[0]
    property int labelWeight: pg.label_weight

    readonly property var pg: lk.shape.settings.page
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    // One device pixel in Qt units, which a line may miss the slot by.
    readonly property real dot: 1 / (Window.window ? Window.window.devicePixelRatio : Screen.devicePixelRatio)

    // Whether the label and the line under it both stand whole.
    readonly property bool whole: width > 0 && !name.truncated && !hint.truncated

    // The lines of metrics `m` a text gets in the slot beside `taken` of the other text, each line whole pixels as Text
    // lays it out, a line that misses by less than a device pixel too: one at least, so a short slot cuts the hint first.
    function lines(m, taken) {
        return Math.max(1, Math.ceil((w.slot - w.spacing - taken + w.dot) / Math.ceil(m.height)) - 1);
    }

    spacing: pg.label_px[2]

    Line {
        id: name
        text: w.label
        lines: w.lines(nameM, Math.ceil(saidM.height))
        size: w.labelPx
        weight: w.labelWeight
        color: w.ink
    }
    Line {
        id: hint
        text: w.said
        lines: w.lines(saidM, name.height)
        size: w.pg.label_px[1]
        weight: w.lk.look.legend_weight
        color: w.dim
    }

    // A text of the row: `lines` lines at most, cut with an ellipsis past them.
    component Line: LongLabel {
        required property real size
        required property int weight
        required property int lines
        width: parent.width
        visible: text !== ""
        wrapMode: Text.Wrap
        maximumLineCount: lines
        elide: Text.ElideRight
        horizontalAlignment: w.ar ? Text.AlignRight : Text.AlignLeft
        font.family: w.res.fam.ui
        font.pixelSize: size * w.wordScale
        font.weight: weight
    }
    // A line of the label and of the hint, unhinted as the labels draw them, which the slot must hold.
    FontMetrics {
        id: nameM
        font.hintingPreference: Font.PreferNoHinting
        font.family: w.res.fam.ui
        font.pixelSize: w.labelPx * w.wordScale
        font.weight: w.labelWeight
    }
    FontMetrics {
        id: saidM
        font.hintingPreference: Font.PreferNoHinting
        font.family: w.res.fam.ui
        font.pixelSize: w.pg.label_px[1] * w.wordScale
    }
}
