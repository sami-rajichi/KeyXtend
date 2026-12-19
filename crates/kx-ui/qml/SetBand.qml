// Translate into's band (mock-up .band): the strip's name and the row's hint, then the strip as it will look, Translate
// wearing the chosen language's badge and, over it, its tip. Readers hear the words and skip the strip, as the mock-up
// hides it; Arabic flips the words only.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes

Rectangle {
    id: band

    // The look, the fonts and icons, the hub's band (`{title, hint, caps}`), whether the texts are Arabic, and whether
    // buttons show their tips, as the live strip's tip follows it.
    required property var lk
    required property var res
    required property var view
    required property bool ar
    required property bool tips

    readonly property var g: lk.shape.settings.langs
    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    readonly property var caps: view ? view.caps : []
    // The keycap that wears the badge, null while no language is chosen; the tip, for the tests.
    readonly property Item aimed: {
        const at = caps.findIndex(c => !!c.badge);
        return at < 0 || at >= keys.count ? null : keys.itemAt(at);
    }
    readonly property alias tip: tip

    height: g.band_px[0]
    radius: lk.look.key_radius_px
    color: p.pop_bg
    border.width: lk.shape.line.px
    border.color: p.pop_line

    // The words (.lb): the strip's name in bold over the row's hint, no wider than the band allows.
    Column {
        id: words
        x: band.g.band_px[2]
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(band.g.band_px[3], Math.max(title.implicitWidth, hint.implicitWidth))
        spacing: band.pg.label_px[2]
        LongLabel {
            id: title
            width: parent.width
            text: band.view ? band.view.title : ""
            wrapMode: Text.Wrap
            horizontalAlignment: band.ar ? Text.AlignRight : Text.AlignLeft
            font.family: band.res.fam.ui
            font.pixelSize: band.pg.label_px[0] * band.wordScale
            font.weight: band.pg.label_weight
            color: band.p.pop_ink
            Accessible.ignored: false
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
        LongLabel {
            id: hint
            width: parent.width
            text: band.view ? band.view.hint : ""
            wrapMode: Text.Wrap
            maximumLineCount: band.pg.hint_lines
            elide: Text.ElideRight
            horizontalAlignment: band.ar ? Text.AlignRight : Text.AlignLeft
            font.family: band.res.fam.ui
            font.pixelSize: band.pg.label_px[1] * band.wordScale
            color: band.p.pop_muted
            Accessible.ignored: false
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }

    // The strip and its tip as they will look, shrunk whole into a band too narrow for them, as a picture (P15).
    Item {
        id: strip
        // A picture, which may shrink, unlike text elsewhere.
        readonly property bool picture: true
        x: words.x + words.width + band.g.band_px[1]
        width: plate.width
        height: band.height
        transformOrigin: Item.Left
        scale: Math.min(1, Math.max(0, band.width - x - band.g.band_px[2]) / Math.max(1, width))
        // The strip on its plate (.strip), with room above it for the tip; left to right in every language (ADR-0020).
        Rectangle {
            id: plate
            readonly property real pad: band.lk.shape.chips.pad_px
            y: (band.height - band.g.strip_px[1] - height) / 2 + band.g.strip_px[1]
            width: row.width + 2 * pad
            height: row.height + 2 * pad
            radius: band.lk.look.window_radius_px
            color: band.p.plate
            border.width: band.lk.contrast ? band.lk.shape.line.px : 0
            border.color: band.p.pop_line
            Row {
                id: row
                x: plate.pad
                y: plate.pad
                layoutDirection: Qt.LeftToRight
                Repeater {
                    id: keys
                    model: band.caps
                    delegate: SelKey {
                        required property var modelData
                        chip: modelData
                        acted: false
                        live: false
                        icons: true
                        words: true
                        lk: band.lk
                        res: band.res
                        s: 1
                        row: band.g.strip_px[0] + band.lk.look.gap_px
                        ar: band.ar
                        Accessible.ignored: true
                    }
                }
            }
        }

        // Translate's tip (.tipb): ending where its keycap ends, over it, its arrow pointing down at it; a target with no
        // name has none, nor does any while tips are off, as the live keycap shows it.
        Rectangle {
            id: tip
            readonly property Item at: band.aimed
            visible: band.tips && !!at && !!at.chip.tip
            x: at ? plate.x + row.x + at.x + at.width - at.inset - width : 0
            y: at ? plate.y + row.y + at.inset - band.g.tip_px[4] - height : 0
            width: said.implicitWidth + 2 * band.g.tip_px[1]
            height: said.implicitHeight + 2 * band.g.tip_px[0]
            radius: band.g.tip_px[2]
            color: band.p.pop_ink
            // A tip, so its words keep curves as every tip's do.
            Label {
                id: said
                anchors.centerIn: parent
                text: tip.at ? tip.at.chip.tip : ""
                font.family: band.res.fam.ui
                font.pixelSize: band.g.tip_px[3] * band.wordScale
                color: band.p.pop_bg
            }
            Shape {
                readonly property real arrow: band.g.tip_px[5]
                x: tip.width - band.g.tip_px[6] - 2 * arrow
                y: tip.height
                width: 2 * arrow
                height: arrow
                ShapePath {
                    strokeWidth: -1
                    fillColor: band.p.pop_ink
                    PathPolyline {
                        path: [Qt.point(0, 0), Qt.point(2 * band.g.tip_px[5], 0), Qt.point(band.g.tip_px[5], band.g.tip_px[5]), Qt.point(0, 0)]
                    }
                }
            }
        }
    }
}
