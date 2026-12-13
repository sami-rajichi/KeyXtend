// Translate into (mock-up translateView): the band, then the languages as radio rows, a page at a time: each by its code,
// its own name over its name in the window's language, the tag on one of the keyboard's, and the tick on the chosen
// one, which a click picks. Arabic flips the words only; each language's own name reads in its own direction.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: langs

    // The look, the fonts and icons, the hub's Translate view (`{band, rows}`), whether the texts are Arabic and buttons
    // show their tips, the rows a page holds, the page's name, which readers hear on the group, and whether a newer
    // version saved the section.
    required property var lk
    required property var res
    required property var view
    required property bool ar
    required property bool tips
    property int per: 1
    property string name: ""
    property bool readOnly: false

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var l: lk.shape.settings.lists
    readonly property var g: lk.shape.settings.langs
    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    readonly property SetNames names: SetNames {}
    // A row's height: the mock-up's, or less when the page's rows share the room under the band, never under a slot's
    // least, as the hub pages only the languages that fit at it (P15).
    readonly property real rowH: Math.max(pg.slot_least_px, Math.min(l.row_px[0],
        (height - band.height - per * l.row_px[1]) / Math.max(1, per)))
    // The band, for the tests.
    readonly property alias band: band

    Column {
        width: parent.width
        spacing: langs.l.row_px[1]
        SetBand {
            id: band
            width: parent.width
            lk: langs.lk
            res: langs.res
            view: langs.view.band
            ar: langs.ar
            tips: langs.tips
        }
        // The radio group (.llist), named as the page.
        Column {
            width: parent.width
            spacing: langs.l.row_px[1]
            Accessible.role: Accessible.Grouping
            Accessible.name: langs.name
            Repeater {
                model: langs.view.rows
                delegate: Item {
                    id: lang
                    required property var modelData
                    readonly property bool on: modelData.on
                    // Marks a language row for the tests, and its fill and ink.
                    readonly property bool radio: true
                    readonly property color fill: on ? langs.p.pop_sel : langs.p.pop_bg
                    readonly property color ink: on ? langs.lk.sel_ink : langs.p.pop_ink

                    width: parent.width
                    height: langs.rowH
                    enabled: !langs.readOnly
                    opacity: enabled ? 1 : langs.lk.shape.panel.off_share
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: modelData.name
                    Accessible.checkable: true
                    Accessible.checked: on
                    Accessible.onPressAction: lang.pick()

                    function pick() {
                        if (!on && enabled)
                            langs.acted(langs.names.acts.lang, "", modelData.code, 0);
                    }

                    // The row, and the chosen one's ring (.lrow.sel.ring).
                    Rectangle {
                        anchors.fill: parent
                        radius: langs.lk.look.key_radius_px
                        color: lang.fill
                        border.width: lang.on ? langs.lk.shape.settings.cards.ring_px : 0
                        border.color: langs.p.ring
                        Hover {
                            lk: langs.lk
                            radius: parent.radius
                            visible: !lang.on && lang.enabled && area.containsMouse
                            tint: area.pressed ? langs.p.press : langs.p.hover
                        }
                    }
                    // Its code (.code), upper-cased.
                    Rectangle {
                        id: code
                        x: langs.l.row_px[2]
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(langs.g.code_px[0], badge.implicitWidth + 2 * langs.g.code_px[2])
                        height: Math.min(langs.g.code_px[1], lang.height)
                        radius: langs.g.code_px[3]
                        color: langs.p.chip_bg
                        border.width: langs.lk.shape.line.px
                        border.color: langs.p.pop_line
                        LongLabel {
                            id: badge
                            anchors.centerIn: parent
                            text: lang.modelData.badge
                            font.family: langs.res.fam.latin
                            font.pixelSize: langs.g.code_px[4]
                            font.weight: langs.g.code_weight
                            color: langs.lk.contrast ? langs.p.legend : langs.p.pop_ink
                        }
                    }
                    // Its own name over its name in the window's language (.lb); a row shorter than both shrinks them
                    // to fit, keeping their width, as a list row's do.
                    Column {
                        readonly property real room: Math.max(0, tail.x - x - langs.l.row_px[3])
                        x: code.x + code.width + langs.l.row_px[3]
                        y: (lang.height - height) / 2
                        width: scale > 0 ? room / scale : 0
                        scale: implicitHeight > lang.height ? Math.max(0, lang.height) / implicitHeight : 1
                        transformOrigin: Item.Left
                        spacing: langs.pg.label_px[2]
                        // One line of its own font's height: a script no installed font holds falls back to a font with
                        // taller lines (Noto Sans Arabic's on a plain Ubuntu), which must not grow the row (P15).
                        LongLabel {
                            width: parent.width
                            text: lang.modelData.own
                            elide: Text.ElideRight
                            lineHeightMode: Text.FixedHeight
                            lineHeight: Math.ceil(ownM.height)
                            horizontalAlignment: langs.ar ? Text.AlignRight : Text.AlignLeft
                            font.family: langs.res.fam.ui
                            font.pixelSize: langs.pg.label_px[0] * langs.wordScale
                            font.weight: langs.pg.label_weight
                            color: lang.ink
                        }
                        LongLabel {
                            width: parent.width
                            text: lang.modelData.name
                            elide: Text.ElideRight
                            horizontalAlignment: langs.ar ? Text.AlignRight : Text.AlignLeft
                            font.family: langs.res.fam.ui
                            font.pixelSize: langs.pg.label_px[1] * langs.wordScale
                            color: lang.on ? lang.ink : langs.p.pop_muted
                        }
                    }
                    // The tag on one of the keyboard's languages (.own), then the chosen one's tick (.tick).
                    Row {
                        id: tail
                        anchors.right: parent.right
                        anchors.rightMargin: langs.l.row_px[2]
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: langs.l.row_px[3]
                        Rectangle {
                            id: tag
                            visible: lang.modelData.yours !== ""
                            anchors.verticalCenter: parent.verticalCenter
                            width: yours.implicitWidth + 2 * langs.g.own_px[1]
                            height: yours.implicitHeight + 2 * langs.g.own_px[0]
                            radius: height / 2
                            color: langs.p.pop_hover
                            LongLabel {
                                id: yours
                                anchors.centerIn: parent
                                text: lang.modelData.yours
                                font.family: langs.res.fam.ui
                                font.pixelSize: langs.g.own_px[2] * langs.wordScale
                                font.weight: langs.g.own_weight
                                color: langs.lk.sel_ink
                            }
                        }
                        Icon {
                            visible: lang.on
                            anchors.verticalCenter: parent.verticalCenter
                            icon: langs.lk.icons.settings.lists.ticked
                            base: langs.res.icons
                            ext: langs.res.ext
                            px: langs.g.tick_px
                            tint: langs.lk.sel_ink
                        }
                    }
                    // A row acts at let-go (ADR-0024).
                    Act {
                        id: area
                        anchors.fill: parent
                        hoverEnabled: true
                        onActed: lang.pick()
                    }
                }
            }
        }
    }
    // A line of a language's own name, unhinted as its label draws it.
    FontMetrics {
        id: ownM
        font.hintingPreference: Font.PreferNoHinting
        font.family: langs.res.fam.ui
        font.pixelSize: langs.pg.label_px[0] * langs.wordScale
        font.weight: langs.pg.label_weight
    }
}
