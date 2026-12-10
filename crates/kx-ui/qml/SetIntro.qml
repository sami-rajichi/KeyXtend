// A list sub-page's line over its rows (mock-up .intro), or, dimmed, the line in the rows' place when there are none
// (.intro.dim); two lines at most, reading from the right in Arabic.
import QtQuick

LongLabel {
    id: intro

    // The look, the fonts, whether the text is Arabic, and whether it stands in for rows.
    required property var lk
    required property var res
    required property bool ar
    property bool dim: false

    readonly property var pg: lk.shape.settings.page

    topPadding: dim ? pg.aside_px[1] : 0
    bottomPadding: topPadding
    leftPadding: dim ? pg.aside_px[2] : 0
    rightPadding: leftPadding
    wrapMode: Text.Wrap
    maximumLineCount: pg.hint_lines
    elide: Text.ElideRight
    horizontalAlignment: ar ? Text.AlignRight : Text.AlignLeft
    font.family: res.fam.ui
    font.pixelSize: (dim ? pg.aside_px[0] : lk.shape.settings.tiles.intro_px[0]) * (ar ? lk.look.arabic_scale : 1)
    font.weight: lk.look.legend_weight
    color: dim ? lk.palette.legend_2_plate : lk.palette.legend
    Accessible.ignored: false
    Accessible.role: Accessible.StaticText
    Accessible.name: text
}
