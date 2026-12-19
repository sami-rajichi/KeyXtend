// Arrange shortcuts (mock-up arrangeView, .intro, .grid, .stl, .nb): the line over the tiles, or the saved line with its
// check, then the page's tiles in the theme's grid, each the shortcut's icon over its name. A click ticks a tile and
// shows its number in the corner; a short page keeps the grid's cells, and Arabic flips the words only, not the grid.
pragma ComponentBehavior: Bound
import QtQuick
import "icons.js" as Icons

Item {
    id: arr

    // The look, the fonts and icons, the hub's Arrange view, whether its texts are Arabic, and whether a newer version
    // saved the section, so the tiles dim (plan edge 4).
    required property var lk
    required property var res
    required property var view
    required property bool ar
    property bool readOnly: false
    // Hands a line to screen readers; a test puts its own in place to hear what is told.
    property var announce: said => line.Accessible.announce(said)

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    // The saved line is a status (.intro.ok role=status): readers hear it as it comes, wherever the focus stands.
    readonly property bool saved: view.saved
    onSavedChanged: if (saved) announce(view.line)

    readonly property var t: lk.shape.settings.tiles
    readonly property var p: lk.palette
    readonly property var pg: lk.shape.settings.page
    readonly property SetNames names: SetNames {}
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    readonly property int cols: t.grid[0]
    readonly property int rows: t.grid[1]
    // The grid's top, under the line, and one cell's size.
    readonly property real gridY: intro.height + pg.slot_px[1]
    readonly property real cellW: (width - (cols - 1) * t.gap_px) / cols
    readonly property real cellH: (height - gridY - (rows - 1) * t.gap_px) / rows
    // The lines a name gets under its icon: `hint_lines`, fewer in a short cell, one at least; text never shrinks (P15).
    readonly property int lines: Math.max(1, Math.min(pg.hint_lines,
        Math.floor((cellH - 2 * t.tile_px[0] - t.tile_px[2] - t.tile_px[1]) / nameM.height)))

    // The line (.intro), or once saved its check and the bolder line (.intro.ok).
    Row {
        id: intro
        width: parent.width
        spacing: arr.view.saved ? arr.t.intro_px[2] : 0
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            visible: arr.view.saved
            icon: arr.lk.icons.settings.saved
            base: arr.res.icons
            ext: arr.res.ext
            px: arr.t.intro_px[1]
            tint: arr.p.ring
        }
        LongLabel {
            id: line
            width: parent.width - (arr.view.saved ? arr.t.intro_px[1] + parent.spacing : 0)
            text: arr.view.line
            wrapMode: Text.Wrap
            maximumLineCount: arr.pg.hint_lines
            elide: Text.ElideRight
            horizontalAlignment: arr.ar ? Text.AlignRight : Text.AlignLeft
            font.family: arr.res.fam.ui
            font.pixelSize: arr.t.intro_px[0] * arr.wordScale
            font.weight: arr.view.saved ? arr.t.intro_weight : arr.lk.look.legend_weight
            color: arr.p.legend
            Accessible.ignored: false
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
    // A line of a tile's name.
    FontMetrics {
        id: nameM
        font.family: arr.res.fam.ui
        font.pixelSize: arr.t.tile_px[3] * arr.wordScale
        font.weight: arr.lk.look.legend_weight
    }
    // The tiles in the grid's cells, left to right in every language; readers hear each as ticked or not.
    Repeater {
        model: arr.view.tiles
        delegate: SetKey {
            id: cell
            required property var modelData
            required property int index
            readonly property var tile: modelData
            readonly property bool ticked: tile.number !== null
            x: (index % arr.cols) * (arr.cellW + arr.t.gap_px)
            y: arr.gridY + Math.floor(index / arr.cols) * (arr.cellH + arr.t.gap_px)
            width: arr.cellW
            height: arr.cellH
            lk: arr.lk
            res: arr.res
            name: tile.label
            lit: ticked
            can: !arr.readOnly
            role: Accessible.CheckBox
            checkable: true
            ar: arr.ar
            onClicked: arr.acted(arr.names.acts.tile, "", cell.tile.id, 0)

            Column {
                anchors.centerIn: parent
                anchors.verticalCenterOffset: -cell.lift
                width: parent.width - 2 * arr.t.tile_px[0]
                spacing: arr.t.tile_px[1]
                Icon {
                    anchors.horizontalCenter: parent.horizontalCenter
                    icon: Icons.of(arr.lk.icons, cell.tile.icon)
                    base: arr.res.icons
                    ext: arr.res.ext
                    px: arr.t.tile_px[2]
                    tint: cell.ink
                }
                LongLabel {
                    width: parent.width
                    text: cell.tile.name
                    wrapMode: Text.Wrap
                    maximumLineCount: arr.lines
                    elide: Text.ElideRight
                    horizontalAlignment: Text.AlignHCenter
                    font.family: arr.res.fam.ui
                    font.pixelSize: arr.t.tile_px[3] * arr.wordScale
                    font.weight: arr.lk.look.legend_weight
                    color: cell.ink
                }
            }
            // The tick's number (.nb) in the tile's corner, a pill in the badge's colours.
            Rectangle {
                readonly property bool badge: true
                visible: cell.ticked
                x: arr.t.badge_px[3]
                y: arr.t.badge_px[3]
                height: arr.t.badge_px[0]
                width: Math.max(height, number.implicitWidth + 2 * arr.t.badge_px[1])
                radius: height / 2
                color: arr.p.badge_bg
                LongLabel {
                    id: number
                    anchors.centerIn: parent
                    text: cell.ticked ? String(cell.tile.number) : ""
                    font.family: arr.res.fam.ui
                    font.pixelSize: arr.t.badge_px[2]
                    font.weight: arr.t.badge_weight
                    color: arr.p.badge_ink
                }
            }
        }
    }
}
