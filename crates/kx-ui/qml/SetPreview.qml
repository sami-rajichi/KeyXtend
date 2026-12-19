// Keyboard parts' preview (mock-up preview(), .pv, .mini): the keyboard in miniature with the top-bar parts that show,
// the word chips the lane offers, the main keys and the side block in its dashed outline, then the note of what always
// stays beside the room in words. A picture, so readers skip it; the switches say it all.
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Shapes
import "icons.js" as Icons

Rectangle {
    id: pv

    // The look, the fonts and icons, the hub's preview, whether its texts are Arabic, and the keyboard's board (null
    // while none shows): a size letter per preset, the one now lit (null between presets).
    required property var lk
    required property var res
    required property var view
    required property bool ar
    property var board: null
    readonly property var preset: board ? board.preset : null
    readonly property var letters: board ? view.letters.slice(0, board.presets.length) : view.letters

    // What it draws, for the tests: the chips, the size letters, each part, and the miniature's plate.
    readonly property bool preview: true
    readonly property int chips: words.count
    readonly property int sized: sizes.count
    readonly property bool sideShown: view.side
    readonly property bool menuShown: view.wordMenu
    readonly property bool modeShown: view.mode
    readonly property bool sizesShown: view.sizes
    readonly property color plate: p.plate

    readonly property var sh: lk.shape.settings.preview
    readonly property var p: lk.palette
    readonly property var icons: lk.icons.bar
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    // The miniature's height, the panel's with it whole, and the share of its size the room keeps, down to none (P15).
    readonly property real miniH: sh.mini_px[2] + sh.bar_px[0] + sh.mini_px[1] + sh.body_px[0] + sh.mini_px[4]
    readonly property real need: 2 * sh.panel_px[1] + miniH + sh.panel_px[0] + said.height
    readonly property real shrink: Math.max(0, Math.min(1, (height - need + miniH) / miniH))
    // The note's lines: a hint's at most where a wider font needs them and the panel holds them, one at least (P15).
    readonly property int lines: Math.max(1, Math.min(lk.shape.settings.page.hint_lines,
        Math.floor((height - 2 * sh.panel_px[1]) / Math.ceil(noteM.height))))
    // The miniature and its note, for the tests.
    readonly property alias body: body

    radius: lk.look.key_radius_px
    color: p.pop_bg
    border.width: lk.shape.line.px
    border.color: p.pop_line

    // The miniature over the note, in the middle of the panel and never closer to its edges than its padding; a short
    // panel shrinks the miniature from its top, never the note.
    Column {
        id: body
        anchors.horizontalCenter: parent.horizontalCenter
        y: Math.max(pv.sh.panel_px[1], (pv.height - height) / 2)
        width: parent.width - 2 * pv.sh.panel_px[2]
        spacing: pv.sh.panel_px[0]
        Item {
            width: parent.width
            height: pv.miniH * pv.shrink
            visible: pv.shrink > 0
            Rectangle {
                id: mini
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(pv.sh.mini_px[0], parent.width)
                height: pv.miniH
                transformOrigin: Item.Top
                scale: pv.shrink
                radius: pv.lk.look.window_radius_px
                color: pv.plate
                // The top bar (.mtop): grip, chips, then the parts that show, Minimise and Close.
                Item {
                    id: top
                    x: pv.sh.mini_px[3]
                    y: pv.sh.mini_px[2]
                    width: parent.width - 2 * x
                    height: pv.sh.bar_px[0]
                    Part {
                        id: grip
                        anchors.left: parent.left
                        icon: pv.icons.grip
                    }
                    Item {
                        anchors.left: grip.right
                        anchors.right: ends.left
                        anchors.margins: pv.sh.bar_px[1]
                        height: parent.height
                        clip: true
                        Row {
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: pv.sh.bar_px[1]
                            Repeater {
                                id: words
                                model: pv.view.words
                                delegate: Chip {}
                            }
                        }
                    }
                    Row {
                        id: ends
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: pv.sh.bar_px[1]
                        Part {
                            visible: pv.menuShown
                            icon: pv.lk.icons.words.menu
                        }
                        Part {
                            visible: pv.modeShown
                            icon: pv.icons[Icons.mode(pv.lk.dark)]
                        }
                        Part {
                            visible: pv.sizesShown
                            icon: pv.icons.smaller
                        }
                        Part {
                            visible: pv.sizesShown
                            icon: pv.icons.bigger
                        }
                        Repeater {
                            id: sizes
                            model: pv.sizesShown ? pv.letters : []
                            delegate: Letter {}
                        }
                        Part {
                            icon: pv.icons.minimise
                        }
                        Part {
                            icon: pv.icons.close
                        }
                    }
                }
                // The body (.mbody): the main keys, then the side block in its dashed outline while it shows.
                Row {
                    x: pv.sh.mini_px[3]
                    y: top.y + top.height + pv.sh.mini_px[1]
                    width: parent.width - 2 * x
                    height: pv.sh.body_px[0]
                    spacing: pv.sh.body_px[1]
                    Keys {
                        width: parent.width - (side.visible ? side.width + parent.spacing : 0)
                        height: parent.height
                        grid: pv.sh.keys
                        fill: pv.p.key
                    }
                    Item {
                        id: side
                        visible: pv.sideShown
                        width: pv.sh.side_px[0]
                        height: parent.height
                        Keys {
                            anchors.fill: parent
                            anchors.margins: pv.sh.side_px[1]
                            grid: pv.sh.side_keys
                            fill: pv.p.key_act
                        }
                        Shape {
                            anchors.fill: parent
                            anchors.margins: -pv.sh.side_px[4]
                            ShapePath {
                                strokeColor: pv.p.ring
                                strokeWidth: pv.sh.side_px[3]
                                strokeStyle: ShapePath.DashLine
                                fillColor: "transparent"
                                PathRectangle {
                                    width: side.width + 2 * pv.sh.side_px[4]
                                    height: side.height + 2 * pv.sh.side_px[4]
                                    radius: pv.sh.side_px[2]
                                }
                            }
                        }
                    }
                }
                // The corner handle (.mcorner), hanging past the plate's corner.
                Rectangle {
                    x: parent.width + pv.sh.corner_px[1] - width
                    y: parent.height + pv.sh.corner_px[1] - height
                    width: pv.sh.corner_px[0]
                    height: width
                    radius: width / 2
                    color: pv.plate
                    border.width: pv.lk.shape.line.px
                    border.color: pv.p.pop_line
                    Icon {
                        anchors.centerIn: parent
                        icon: pv.icons.corner
                        base: pv.res.icons
                        ext: pv.res.ext
                        px: pv.sh.corner_px[2]
                        tint: pv.p.legend_2_plate
                    }
                }
            }
        }
        // The note (.pvn): what always stays, and the room in words, bold at the end; none without prediction.
        Item {
            id: said
            width: parent.width
            height: Math.max(note.height, room.height)
            LongLabel {
                id: note
                x: pv.ar ? parent.width - width : 0
                width: parent.width - (room.visible ? room.implicitWidth + pv.sh.note_px[1] : 0)
                text: pv.view.note
                horizontalAlignment: pv.ar ? Text.AlignRight : Text.AlignLeft
                wrapMode: Text.Wrap
                maximumLineCount: pv.lines
                elide: Text.ElideRight
                font.family: pv.res.fam.ui
                font.pixelSize: pv.sh.note_px[0] * pv.wordScale
                color: pv.p.pop_muted
            }
            LongLabel {
                id: room
                visible: text !== ""
                x: pv.ar ? 0 : parent.width - width
                text: pv.view.room || ""
                font.family: pv.res.fam.ui
                font.pixelSize: pv.sh.note_px[0] * pv.wordScale
                font.weight: pv.lk.shape.settings.page.label_weight
                color: pv.p.pop_ink
            }
        }
    }

    // A line of the note, as its label draws it.
    FontMetrics {
        id: noteM
        font: note.font
    }

    // A top-bar button (.tb): its icon in the plate's second legend.
    component Part: Item {
        id: part
        property string icon: ""
        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        width: pv.sh.bar_px[2]
        height: pv.sh.bar_px[3]
        Icon {
            anchors.centerIn: parent
            icon: part.icon
            base: pv.res.icons
            ext: pv.res.ext
            px: pv.sh.bar_px[5]
            tint: pv.p.legend_2_plate
        }
    }
    // A size letter (.sml), lit with the ring's line under it when the keyboard's size is that preset.
    component Letter: Item {
        id: letter
        required property string modelData
        required property int index
        readonly property bool lit: pv.preset === index
        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        width: pv.sh.size_px[0]
        height: pv.sh.bar_px[3]
        LongLabel {
            anchors.centerIn: parent
            text: letter.modelData
            font.family: pv.res.fam.ui
            font.pixelSize: pv.sh.size_px[1] * pv.wordScale
            font.weight: pv.sh.size_weight
            color: letter.lit ? pv.p.legend : pv.p.legend_2_plate
        }
        Rectangle {
            visible: letter.lit
            anchors.bottom: parent.bottom
            width: parent.width
            height: pv.sh.size_px[2]
            color: pv.p.ring
        }
    }
    // A word chip (.mch span): a sample word on the chip colour, read in its own direction.
    component Chip: Rectangle {
        id: chip
        required property string modelData
        width: word.implicitWidth + 2 * pv.sh.chip_px[1]
        height: pv.sh.chip_px[0]
        radius: pv.sh.chip_px[2]
        color: pv.p.chip_bg
        LongLabel {
            id: word
            anchors.centerIn: parent
            text: chip.modelData
            font.family: pv.res.fam.ui
            font.pixelSize: pv.sh.chip_px[3] * pv.wordScale
            color: pv.p.legend
        }
    }
    // A block of keys (.mmain, .mside): `grid` columns and rows of caps in `fill`.
    component Keys: Grid {
        id: keys
        required property var grid
        required property color fill
        columns: grid[0]
        rows: grid[1]
        spacing: pv.sh.body_px[2]
        Repeater {
            model: keys.grid[0] * keys.grid[1]
            delegate: Rectangle {
                width: (keys.width - (keys.grid[0] - 1) * keys.spacing) / keys.grid[0]
                height: (keys.height - (keys.grid[1] - 1) * keys.spacing) / keys.grid[1]
                radius: pv.sh.body_px[3]
                color: keys.fill
            }
        }
    }
}
