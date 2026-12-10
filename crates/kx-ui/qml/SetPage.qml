// A Settings page (mock-up .page): its heading with Back, the section's icon and name and Advanced, the rows of the page
// shown in `rows` slots, padded so the footer never moves, and the footer. Arabic reads each text from the right in its
// place; the heading's parts read in the language's order, as the header's line does (settings-scene.js rd()).
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: page

    // The look, the fonts and icons, the window's view (null before the desk), the slots a page holds
    // (`[ui] page_rows`) and whether buttons show their tips, which Translate into's strip follows.
    required property var lk
    required property var res
    required property var view
    required property int rows
    required property bool tips
    // Each shipped theme's pictures (`Settings.looks`) and the keyboard's language key view, which cards draw.
    property var looks: ({})
    property var lang: null
    // The keyboard's board (null while none shows), whose presets Keyboard parts' preview letters follow.
    property var board: null
    // The open Arrange or Keyboard parts view, kept while the next view unloads its sub-page, as a row keeps its own;
    // and whether a key asked for the footer's click-only note.
    property var arranged: null
    property var parted: null
    property bool clickOnly: false

    // A click asks the hub for an act: its kind, the row's owner and key, and its argument.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var pg: lk.shape.settings.page
    readonly property bool arranging: !!view && !!view.arrange
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property bool ar: !!view && view.rtl
    // The Advanced page or a sub-page shows Back and its own name after the section's.
    readonly property bool deep: !!view && (view.advanced || !!view.sub)
    readonly property string crumb: !view ? "" : view.sub ? view.sub.name : view.advanced ? view.names.advanced : ""
    // The lit rail button, whose icon the tile shows, so both read one field.
    readonly property var lit: view ? view.rail.find(r => r.on) || null : null
    // A note's band under its row (.intro.dim): one line and its padding, which the page's slots leave room for.
    readonly property real band: notes.height + 2 * pg.aside_px[1]
    readonly property int asides: view ? view.rows.filter(r => !!r.aside).length : 0
    // The slots the page's rows take, as the hub says.
    readonly property int used: view ? view.rows.reduce((n, r) => n + r.slots, 0) : 0
    // A slot's height: the mock-up's, or less when more slots, or the rows and their notes, need the room.
    readonly property real gap: pg.slot_px[1]
    readonly property real room: foot.y - pg.head_px[0]
    readonly property real slot: Math.min(pg.slot_px[0], share(rows, 0),
        used > 0 ? share(used, asides * band) : pg.slot_px[0])

    // The height each of `n` slots gets in the room, its gaps and `taken` left out.
    function share(n, taken) {
        return (room - (n - 1) * gap - taken) / n;
    }

    visible: view !== null

    Binding {
        target: page
        property: "arranged"
        value: page.view ? page.view.arrange : null
        when: page.arranging
        restoreMode: Binding.RestoreNone
    }
    Binding {
        target: page
        property: "parted"
        value: page.view ? page.view.parts : null
        when: !!page.view && !!page.view.parts
        restoreMode: Binding.RestoreNone
    }

    // The heading (.ph): Back, the section's tile, its name and the crumb, and Advanced at the end.
    Item {
        id: head
        width: parent.width
        height: page.pg.head_px[0] - page.pg.head_px[1]
        PageKey {
            id: back
            visible: page.deep
            icon: page.lk.icons.settings.back
            text: page.view ? page.view.names.back : ""
            onClicked: page.acted(page.names.acts.back, "", "", 0)
        }
        Rectangle {
            id: tile
            x: back.visible ? back.width + page.pg.head_px[2] : 0
            anchors.verticalCenter: parent.verticalCenter
            width: page.pg.tile_px[0]
            height: width
            radius: page.lk.look.key_radius_px
            color: page.p.pop_bg
            border.width: page.lk.shape.line.px
            border.color: page.p.pop_line
            Icon {
                anchors.centerIn: parent
                icon: page.lit ? page.lk.icons.settings.sections[page.lit.icon] || "" : ""
                base: page.res.icons
                ext: page.res.ext
                px: page.pg.tile_px[1]
                tint: page.p.ring
            }
        }
        // The name, then the crumb's chevron and words (.ph h2): one block after the tile, as wide as its parts, read
        // from the right inside it in Arabic.
        Item {
            id: line
            readonly property real gap: page.pg.heading_px[2]
            readonly property real crumbs: page.crumb ? 2 * gap + chev.width + sub.width : 0
            readonly property real room: (more.visible ? more.x - page.pg.head_px[2] : head.width) - x
            x: tile.x + tile.width + page.pg.head_px[2]
            width: Math.max(0, Math.min(name.implicitWidth + crumbs, room))
            height: parent.height
            LongLabel {
                id: name
                anchors.verticalCenter: parent.verticalCenter
                x: page.ar ? line.width - width : 0
                width: Math.max(0, Math.min(implicitWidth, line.width - line.crumbs))
                text: page.view ? page.view.title : ""
                elide: Text.ElideRight
                font.family: page.res.fam.ui
                font.pixelSize: page.pg.heading_px[0] * (page.ar ? page.lk.look.arabic_scale : 1)
                font.weight: page.pg.heading_weight
                color: page.p.pop_ink
            }
            Icon {
                id: chev
                anchors.verticalCenter: parent.verticalCenter
                visible: page.crumb !== ""
                x: page.ar ? name.x - line.gap - width : name.width + line.gap
                mirror: page.ar
                icon: page.lk.icons.settings.crumb
                base: page.res.icons
                ext: page.res.ext
                px: page.pg.heading_px[1]
                tint: page.p.legend_2_plate
            }
            LongLabel {
                id: sub
                anchors.verticalCenter: parent.verticalCenter
                visible: page.crumb !== ""
                x: page.ar ? chev.x - line.gap - width : chev.x + chev.width + line.gap
                text: page.crumb
                font.family: page.res.fam.ui
                font.pixelSize: page.pg.heading_px[1] * (page.ar ? page.lk.look.arabic_scale : 1)
                font.weight: page.pg.label_weight
                color: page.p.pop_ink
            }
        }
        PageKey {
            id: more
            anchors.right: parent.right
            visible: !!page.view && page.view.hasAdvanced && !page.deep
            icon: page.lk.icons.settings.advanced
            text: page.view ? page.view.names.advanced : ""
            onClicked: page.acted(page.names.acts.advanced, "", "", 0)
        }
    }
    // The rows (.rows), each as many slots high as the hub says, and its note's band; a row drawn as cards takes more
    // than one slot.
    Column {
        y: page.pg.head_px[0]
        width: parent.width
        spacing: page.gap
        Repeater {
            model: page.rows
            delegate: SetRow {
                id: rowAt
                required property int index
                width: parent.width
                height: page.slot * rowAt.slots + page.gap * (rowAt.slots - 1) + rowAt.band
                slot: page.slot
                gap: page.gap
                band: row && row.aside ? page.band : 0
                looks: page.looks
                lang: page.lang
                lk: page.lk
                res: page.res
                row: page.view && index < page.view.rows.length ? page.view.rows[index] : null
                ar: page.ar
                onActed: (kind, owner, key, arg) => page.acted(kind, owner, key, arg)
            }
        }
    }
    // A sub-page that draws its own parts in the rows' place: Arrange shortcuts' tiles, or Keyboard parts' switches
    // and preview.
    Loader {
        y: page.pg.head_px[0]
        width: parent.width
        height: page.room
        active: page.arranging && !!page.arranged
        sourceComponent: SetArrange {
            lk: page.lk
            res: page.res
            view: page.arranged
            ar: page.ar
            readOnly: !!page.view && page.view.readOnly
            onActed: (kind, owner, key, arg) => page.acted(kind, owner, key, arg)
        }
    }
    Loader {
        y: page.pg.head_px[0]
        width: parent.width
        height: page.room
        active: !!page.view && !!page.view.parts && !!page.parted
        sourceComponent: SetParts {
            lk: page.lk
            res: page.res
            view: page.parted
            ar: page.ar
            board: page.board
            onActed: (kind, owner, key, arg) => page.acted(kind, owner, key, arg)
        }
    }
    // Apps that need real key presses, Email endings and Features on or off, in the rows' place.
    SetLists {
        y: page.pg.head_px[0]
        width: parent.width
        height: page.room
        lk: page.lk
        res: page.res
        view: page.view
        ar: page.ar
        slot: page.slot
        gap: page.gap
        per: page.rows
        tips: page.tips
        onActed: (kind, owner, key, arg) => page.acted(kind, owner, key, arg)
    }
    SetFoot {
        id: foot
        anchors.bottom: parent.bottom
        width: parent.width
        lk: page.lk
        res: page.res
        view: page.view || ({ note: "", pages: 0, page: 0, pageText: "", readOnly: false, names: { previous: "", next: "" } })
        ar: page.ar
        clickOnly: page.clickOnly
        onTurned: by => page.acted(page.names.acts.page, "", "", by)
        // Arrange's Clear in the note's place and Save order at the end, both dim with no ticks, while a list's actions
        // come with its view. On a section a newer version saved, the read-only note keeps its place.
        lead: FootKey {
            visible: page.arranging && !page.view.readOnly
            icon: page.lk.icons.settings.clear
            text: page.arranged ? page.arranged.clear.name : ""
            can: !!page.arranged && page.arranged.clear.on
            onClicked: page.acted(page.names.acts.clear, "", "", 0)
        }
        actions: [
            FootKey {
                visible: page.arranging
                icon: page.lk.icons.settings.save
                text: page.arranged ? page.arranged.save.name : ""
                can: !!page.arranged && page.arranged.save.on
                lit: true
                onClicked: page.acted(page.names.acts.save, "", "", 0)
            },
            Repeater {
                model: page.view ? page.view.acts : []
                delegate: FootKey {
                    required property var modelData
                    uid: page.res.uid(page.names.ids.foot, modelData.act)
                    icon: modelData.icon
                    text: modelData.name
                    can: modelData.on && !page.view.readOnly
                    lit: modelData.lit
                    onClicked: page.acted(modelData.act, "", "", 0)
                }
            }
        ]
    }

    // A note's line, in the language's size.
    FontMetrics {
        id: notes
        font.family: page.res.fam.ui
        font.pixelSize: page.pg.aside_px[0] * (page.ar ? page.lk.look.arabic_scale : 1)
    }
    // Back or Advanced (.pbtn): a keycap with its icon and word.
    component PageKey: SetKey {
        anchors.verticalCenter: parent.verticalCenter
        width: implicitWidth
        height: page.pg.button_px[0]
        lk: page.lk
        res: page.res
        pad: page.pg.button_px[1]
        padEnd: page.pg.button_px[2]
        gap: page.pg.button_px[3]
        textPx: page.pg.button_px[4]
        iconPx: page.pg.button_px[5]
        ar: page.ar
    }
    // A footer action (.abtn) in the page's look.
    component FootKey: SetFootKey {
        lk: page.lk
        res: page.res
        ar: page.ar
    }
}
