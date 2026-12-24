// One Settings row (mock-up .row): a card with its label and hint at the start and its control, picked by kind and
// style, at the end, or under them where the hub says that they need the width (ADR-0119); a choice drawn as cards
// (.cards) lays them over its slots, under the card when the hub gives one, and a note goes under it all. Readers hear
// it as a named group, or one button when it opens or acts, with its note as the hint; a row of cards is heard as its
// cards' group alone, and one that only says something has no control.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: r

    // The look, the fonts and icons, the row's view (null for a padding slot), and whether its texts are Arabic.
    required property var lk
    required property var res
    required property var row
    required property bool ar
    // A slot's height and the gap between slots, which also parts the words from a control under them; the row takes
    // `slots` of them, then its note's band, if it has one.
    property real slot: height
    property real gap: 0
    property real band: 0
    // Each shipped theme's pictures (`Settings.looks`) and the keyboard's language key view, which cards draw.
    property var looks: ({})
    property var lang: null

    // A click asks the hub for an act on this row.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property var acts: names.acts
    readonly property var kinds: names.kinds
    readonly property var styles: names.styles
    // A choice drawn as cards: the themes, or the language key's designs.
    readonly property bool wide: !!row && (row.style === styles.cards || row.style === styles.keys)
    // The slots it takes, and whether its label and hint show on a card of their own, as the hub says.
    readonly property int slots: row ? row.slots : 1
    readonly property bool headed: !!row && row.head
    // Its control goes under its words, as the hub says; and whether the words stand whole, for the gauge (SetGauge).
    readonly property bool under: !!row && !!row.under
    readonly property bool fitting: !headed || words.whole
    // The last row shown, which the controls draw while a page with fewer rows unloads them (`shown`).
    property var held: null
    readonly property bool whole: !!row && names.opens.indexOf(row.kind) >= 0
    // It only says something, so it has no control.
    readonly property bool bare: !!row && row.kind === kinds.text
    readonly property bool can: !!row && row.live && !row.readOnly
    readonly property bool hot: whole && can && area.containsMouse
    // A hovered row's tint is Highlight in high contrast, so its texts take the selection's ink.
    readonly property color ink: hot ? lk.sel_ink : p.pop_ink
    readonly property real scale: ar ? lk.look.arabic_scale : 1
    // The hint's line: a refused write's note, why the row is off, a tie's note, or the hint.
    readonly property string said: !row ? "" : row.note || row.reason || (row.steps && row.steps.tie) || row.hint
    // What readers hear of that line: all its note says where the line shows less, as a page that did not open.
    readonly property string heard: row && row.heard || said
    // The label over its hint, for the tests, and the height of the note under the row, for the gauge.
    readonly property alias words: words
    readonly property alias noted: aside.contentHeight

    // The row the controls draw: this one, or the last one; a function, so it reads the row however bindings run.
    function shown() {
        return r.row || r.held;
    }
    // Asks the hub for `kind` on this row with `arg`.
    function act(kind, arg) {
        r.acted(kind, r.row.owner, r.row.key, arg);
    }
    // A row that is one button: it does its act, or opens its sub-page.
    function press() {
        if (r.can)
            r.act(r.row.kind === r.kinds.button ? r.acts.press : r.acts.open, 0);
    }

    visible: row !== null
    enabled: !whole || can
    Accessible.role: whole ? Accessible.Button : Accessible.Grouping
    Accessible.name: row ? row.label : ""
    Accessible.id: row ? res.uid(res.uid(names.ids.row, row.owner), row.key) : ""
    Accessible.description: heard
    Accessible.ignored: wide
    Accessible.onPressAction: if (r.whole) r.press()

    Binding {
        target: r
        property: "held"
        value: r.row
        when: !!r.row
        restoreMode: Binding.RestoreNone
    }
    Rectangle {
        id: head
        visible: r.headed
        width: parent.width
        height: r.wide ? r.slot : r.slot * r.slots + r.gap * (r.slots - 1)
        radius: r.lk.look.key_radius_px
        color: r.p.pop_bg
        border.width: r.lk.shape.line.px
        border.color: r.p.pop_line
        Hover {
            lk: r.lk
            radius: parent.radius
            tint: r.p.pop_hover
            visible: r.hot
        }
    }
    // The icon's tile, where the hub gives one, as About's rows have.
    SetTile {
        id: tile
        visible: r.headed && !!r.row.icon
        x: r.pg.row_px[0]
        anchors.verticalCenter: head.verticalCenter
        lk: r.lk
        res: r.res
        icon: r.row && r.row.icon || ""
    }
    // The label over its hint or note (.lb); a row not live shows its line in the look's off ink, faded as far as it
    // still reads (.row.off .lb small).
    SetWords {
        id: words
        visible: r.headed
        x: tile.visible ? tile.x + tile.width + r.pg.row_px[2] : r.pg.row_px[0]
        anchors.verticalCenter: head.verticalCenter
        anchors.verticalCenterOffset: r.under ? -(ctl.height + r.gap) / 2 : 0
        width: Math.max(0, (r.under || !ctl.item ? r.width - r.pg.row_px[1] : ctl.x - r.pg.row_px[2]) - x)
        lk: r.lk
        res: r.res
        ar: r.ar
        slot: head.height - (r.under ? ctl.height + r.gap : 0)
        label: r.row ? r.row.label : ""
        said: r.said
        ink: r.ink
        dim: r.hot ? r.lk.sel_ink : r.row && !r.row.live ? r.lk.off_ink : r.p.pop_muted
    }
    Loader {
        id: ctl
        anchors.right: parent.right
        anchors.rightMargin: r.pg.row_px[1]
        anchors.verticalCenter: head.verticalCenter
        anchors.verticalCenterOffset: r.under ? (words.height + r.gap) / 2 : 0
        sourceComponent: !r.row || r.wide || r.bare ? null : r.whole ? goC
            : r.row.kind === r.kinds.switch ? switchC
            : r.row.kind === r.kinds.number ? stepC : r.row.kind === r.kinds.choice && r.row.style !== r.styles.segments ? stepC
            : choiceC
    }
    // The cards, under the row's card when it has one.
    Loader {
        y: r.headed ? r.slot + r.gap : 0
        width: parent.width
        height: Math.max(0, parent.height - y - r.band)
        sourceComponent: !r.wide || !r.row ? null : r.row.style === r.styles.cards ? themesC : langC
    }
    // The note under the row (.intro.dim), dim on the plate, in its band at the row's foot; readers hear it as text.
    LongLabel {
        id: aside
        visible: r.band > 0
        y: parent.height - r.band
        width: parent.width
        height: r.band
        topPadding: r.pg.aside_px[1]
        leftPadding: r.pg.aside_px[2]
        rightPadding: r.pg.aside_px[2]
        text: r.row && r.row.aside ? r.row.aside : ""
        wrapMode: Text.Wrap
        elide: Text.ElideRight
        horizontalAlignment: r.ar ? Text.AlignRight : Text.AlignLeft
        font.family: r.res.fam.ui
        font.pixelSize: r.pg.aside_px[0] * r.scale
        color: r.p.legend_2_plate
        Accessible.ignored: !visible
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }

    // A switch, after its shortcut example when the hub gives one (.ctl).
    Component {
        id: switchC
        Row {
            spacing: r.lk.shape.settings.controls.combo_px[0]
            Loader {
                anchors.verticalCenter: parent.verticalCenter
                active: !!r.shown().chord
                visible: active
                sourceComponent: SetChord {
                    lk: r.lk
                    res: r.res
                    chord: r.shown().chord
                    ar: r.ar
                    can: r.can
                }
            }
            SetSwitch {
                anchors.verticalCenter: parent.verticalCenter
                lk: r.lk
                res: r.res
                row: r.shown()
                can: r.can
                ar: r.ar
                onClicked: r.act(r.acts.flip, 0)
            }
        }
    }
    Component {
        id: stepC
        SetStepper {
            lk: r.lk
            res: r.res
            row: r.shown()
            can: r.can
            ar: r.ar
            less: r.shown().kind === r.kinds.number ? r.lk.icons.settings.minus : r.lk.icons.settings.previous
            more: r.shown().kind === r.kinds.number ? r.lk.icons.settings.plus : r.lk.icons.settings.next
            onStepped: by => r.act(r.acts.step, by)
        }
    }
    Component {
        id: choiceC
        SetChoice {
            readonly property bool flags: r.shown().kind === r.kinds.toggles
            lk: r.lk
            res: r.res
            row: r.shown()
            can: r.can
            ar: r.ar
            many: r.shown().kind !== r.kinds.choice
            icons: flags ? r.lk.icons.chips : ({})
            sunk: r.names.fluent(r.lk) && !flags
            most: r.width - r.pg.row_px[0] - r.pg.row_px[1]
            onPicked: at => r.act(r.row.kind === r.kinds.chips ? r.acts.tick : flags ? r.acts.toggle : r.acts.pick, at)
        }
    }
    Component {
        id: themesC
        SetThemes {
            lk: r.lk
            res: r.res
            row: r.shown()
            can: r.can
            ar: r.ar
            looks: r.looks
            Accessible.description: r.heard
            onPicked: at => r.act(r.acts.pick, at)
        }
    }
    Component {
        id: langC
        SetLangKey {
            lk: r.lk
            res: r.res
            row: r.shown()
            can: r.can
            ar: r.ar
            lang: r.lang
            Accessible.description: r.heard
            onPicked: at => r.act(r.acts.pick, at)
        }
    }
    // The keycap of a row that opens (.go): a chevron for a sub-page, the act's own icon for a button.
    Component {
        id: goC
        SetKey {
            width: r.lk.shape.settings.controls.go_px[0]
            height: width
            lk: r.lk
            res: r.res
            icon: r.shown().kind !== r.kinds.button ? r.lk.icons.settings.go
                : r.lk.icons.settings.acts[r.shown().action] || ""
            iconPx: r.lk.shape.settings.controls.go_px[1]
            can: r.can
            heard: false
            onClicked: r.press()
        }
    }
    // The whole row acts at let-go, wherever the pointer went (ADR-0024).
    Act {
        id: area
        anchors.fill: parent
        z: -1
        enabled: r.whole && r.can
        hoverEnabled: true
        onActed: r.press()
    }
}
