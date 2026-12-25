// A Settings page (mock-up .page): its heading (SetPageHead), the rows of the page shown in `rows` slots, padded so the
// footer never moves, and the footer. Arabic reads each text from the right in its place.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: page

    // The look, the fonts and icons, the window's view (null before the desk), the slots a page holds as the hub pages
    // them, and whether buttons show their tips, which Translate into's strip follows.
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
    // The open Arrange or Keyboard parts view and About's card, kept while the next view unloads them, as a row keeps
    // its own; and whether a key asked for the footer's click-only note.
    property var arranged: null
    property var parted: null
    property var told: null
    property bool clickOnly: false

    // A click asks the hub for an act: its kind, the row's owner and key, and its argument.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var pg: lk.shape.settings.page
    readonly property bool arranging: !!view && !!view.arrange
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property bool ar: !!view && view.rtl
    // A note's band under its row (.intro.dim): the lines of the list's tallest note, one at least, and its padding,
    // which the page's slots leave room for. The window tells the hub it and the rows' room, which the hub pages by (P15).
    readonly property real band: Math.max(notes.height, gauge.note) + 2 * pg.aside_px[1]
    readonly property int asides: view ? view.rows.filter(r => !!r.aside).length : 0
    // About's card shows, in a slot of its own over the rows.
    readonly property bool carded: !!view && !!view.about
    // The slots the page's rows take, as the hub says, and the card's.
    readonly property int used: view ? view.rows.reduce((n, r) => n + r.slots, carded ? 1 : 0) : 0
    // A slot's height: the mock-up's, or less when more slots, or the rows and their notes, need the room.
    readonly property real gap: pg.slot_px[1]
    readonly property real room: foot.y - pg.head_px[0]
    readonly property real slot: Math.min(pg.slot_px[0], share(rows, 0),
        used > 0 ? share(used, asides * band) : pg.slot_px[0])

    // The rows of `list` whose words need more slots than their own at `per` slots a page, in a language that reads from
    // the right or not (ADR-0119).
    function needs(list, per, rtl) {
        gauge.width = width;
        gauge.per = per;
        gauge.slot = Math.min(pg.slot_px[0], share(per, 0));
        gauge.ar = rtl;
        return gauge.needs(list);
    }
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
    Binding {
        target: page
        property: "told"
        value: page.view ? page.view.about : null
        when: page.carded
        restoreMode: Binding.RestoreNone
    }

    // The heading (.ph): Back, the section's tile, its name and the crumb, and Advanced at the end.
    SetPageHead {
        width: parent.width
        height: page.pg.head_px[0] - page.pg.head_px[1]
        lk: page.lk
        res: page.res
        view: page.view
        onActed: (kind, owner, key, arg) => page.acted(kind, owner, key, arg)
    }
    // The rows (.rows), each as many slots high as the hub says, and its note's band; a row drawn as cards takes more
    // than one slot. About's first page starts with its card.
    Column {
        y: page.pg.head_px[0]
        width: parent.width
        spacing: page.gap
        Loader {
            width: parent.width
            height: page.slot
            active: page.carded && !!page.told
            visible: active
            sourceComponent: SetAbout {
                lk: page.lk
                res: page.res
                view: page.told
                ar: page.ar
                onActed: (kind, owner, key, arg) => page.acted(kind, owner, key, arg)
            }
        }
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
            slot: page.slot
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
            worded: !foot.tightLead
            onClicked: page.acted(page.names.acts.clear, "", "", 0)
        }
        actions: [
            FootKey {
                visible: page.arranging
                icon: page.lk.icons.settings.save
                text: page.arranged ? page.arranged.save.name : ""
                can: !!page.arranged && page.arranged.save.on
                worded: !foot.tight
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
                    worded: !foot.tight
                    lit: modelData.lit
                    onClicked: page.acted(modelData.act, "", "", 0)
                }
            }
        ]
    }

    SetGauge {
        id: gauge
        band: page.room
        gap: page.gap
        lk: page.lk
        res: page.res
    }
    // A note's line, in the language's size.
    FontMetrics {
        id: notes
        font.family: page.res.fam.ui
        font.pixelSize: page.pg.aside_px[0] * (page.ar ? page.lk.look.arabic_scale : 1)
    }
    // A footer action (.abtn) in the page's look.
    component FootKey: SetFootKey {
        lk: page.lk
        res: page.res
        ar: page.ar
    }
}
