// Features on or off (mock-up featuresView, .row, .stat, .rst): one card per feature in the page's slots, with its
// tile's icon, its name, and its hint or, in the warning's band, why it is not running or what is starting; Try again
// where offered, and its switch where it shows. Readers hear each card as a group named by its feature.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: fs

    // The look, the fonts and icons, the hub's feature rows, whether the texts are Arabic, a slot's height and the gap
    // between slots, Try again's word, and whether a newer version saved the section, so nothing acts (plan edge 4).
    required property var lk
    required property var res
    required property var rows
    required property bool ar
    property real slot: 0
    property real gap: 0
    property string retryWord: ""
    property bool readOnly: false

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var l: lk.shape.settings.lists
    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    // The status band's words: the selection's ink in high contrast, where the band is Highlight.
    readonly property color bandInk: lk.contrast ? lk.sel_ink : p.warn_ink
    // One whole turn of the starting loader, in degrees.
    readonly property real turn: 360
    // Its window shows: an item stays visible in a hidden window, where the loader would turn for nothing (ADR-0068).
    readonly property bool shown: !!Window.window && Window.window.visible

    // The lines of metrics `m` a text gets under the name past its band's `pad`, each line whole pixels as Text lays
    // it out: `hint_lines` at most, one at least, so a short slot cuts the hint or note before the words leave (P15).
    function lines(m, pad) {
        return Math.max(1, Math.min(fs.pg.hint_lines,
            Math.floor((fs.slot - fs.pg.label_px[2] - Math.ceil(nameM.height) - pad) / Math.ceil(m.height))));
    }

    Column {
        width: parent.width
        spacing: fs.gap
        Repeater {
            model: fs.rows
            delegate: Rectangle {
                id: card
                required property var modelData
                readonly property var f: modelData
                readonly property bool item: true
                // The words' width beside Try again's word and the switch; where that is narrower than Try again
                // itself, it shows its icon alone (P15).
                readonly property real room: width - words.x - fs.pg.row_px[2] - fs.pg.row_px[1] - again.wide
                    - (flip.visible ? flip.width + ctl.spacing : 0)
                readonly property bool bare: again.visible && room < again.wide
                width: parent.width
                height: fs.slot
                radius: fs.lk.look.key_radius_px
                color: fs.p.pop_bg
                border.width: fs.lk.shape.line.px
                border.color: fs.p.pop_line
                Accessible.role: Accessible.Grouping
                Accessible.name: f.name
                Accessible.id: fs.res.uid(fs.res.uid(fs.names.ids.row, fs.names.subs.features), f.id)
                Accessible.description: f.note || f.hint || ""

                SetTile {
                    id: tile
                    x: fs.pg.row_px[0]
                    anchors.verticalCenter: parent.verticalCenter
                    lk: fs.lk
                    res: fs.res
                    icon: card.f.icon
                }
                // The status's words uncut, unseen and unheard: a wrapped text that is held to one line tells only the
                // width it is cut to, so the drawn one's width would hang on itself.
                Status {
                    id: whole
                    visible: false
                    text: card.f.note || ""
                }
                Column {
                    id: words
                    x: tile.x + tile.width + fs.pg.row_px[2]
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.max(0, ctl.x - x - fs.pg.row_px[2])
                    spacing: fs.pg.label_px[2]
                    LongLabel {
                        width: parent.width
                        text: card.f.name
                        elide: Text.ElideRight
                        horizontalAlignment: fs.ar ? Text.AlignRight : Text.AlignLeft
                        font.family: fs.res.fam.ui
                        font.pixelSize: fs.pg.label_px[0] * fs.wordScale
                        font.weight: fs.pg.label_weight
                        color: fs.p.pop_ink
                    }
                    LongLabel {
                        width: parent.width
                        visible: !card.f.note && !!card.f.hint
                        text: card.f.hint || ""
                        wrapMode: Text.Wrap
                        maximumLineCount: fs.lines(hintM, 0)
                        elide: Text.ElideRight
                        horizontalAlignment: fs.ar ? Text.AlignRight : Text.AlignLeft
                        font.family: fs.res.fam.ui
                        font.pixelSize: fs.pg.label_px[1] * fs.wordScale
                        color: fs.p.pop_muted
                    }
                    // The status (.stat): its icon and words in the warning's band, at the line's start.
                    Rectangle {
                        // Marks the status band for the tests.
                        readonly property bool stat: true
                        readonly property color ink: fs.bandInk
                        visible: !!card.f.note
                        x: fs.ar ? parent.width - width : 0
                        width: Math.min(parent.width, stat.width + 2 * fs.l.status_px[4])
                        height: stat.height + 2 * fs.l.status_px[3]
                        radius: fs.lk.look.key_radius_px
                        color: fs.p.warn
                        Row {
                            id: stat
                            anchors.centerIn: parent
                            spacing: fs.l.status_px[1]
                            Icon {
                                id: mark
                                // The starting loader turns, as the mock-up's does (.stat.run .i); for the tests.
                                readonly property bool turning: spin.running
                                anchors.verticalCenter: parent.verticalCenter
                                icon: card.f.starting ? fs.lk.icons.settings.lists.starting : fs.lk.icons.settings.lists.waiting
                                base: fs.res.icons
                                ext: fs.res.ext
                                px: fs.l.status_px[2]
                                tint: fs.bandInk
                                // One turn each `[moves] spin`; reduced motion makes it 0 ms, so it holds still.
                                Tween on rotation {
                                    id: spin
                                    move: fs.lk.motion.moves.spin
                                    running: !!card.f.starting && card.visible && fs.shown && fs.lk.motion.moves.spin.ms > 0
                                    loops: Animation.Infinite
                                    from: 0
                                    to: fs.turn
                                    onStopped: mark.rotation = 0
                                }
                            }
                            Status {
                                anchors.verticalCenter: parent.verticalCenter
                                width: Math.min(whole.implicitWidth, words.width - mark.width - stat.spacing - 2 * fs.l.status_px[4])
                                text: whole.text
                                wrapMode: Text.Wrap
                                maximumLineCount: fs.lines(noteM, 2 * fs.l.status_px[3])
                                elide: Text.ElideRight
                                color: fs.bandInk
                            }
                        }
                    }
                }
                // Try again (.rst) before the switch, at the card's end.
                Row {
                    id: ctl
                    anchors.right: parent.right
                    anchors.rightMargin: fs.pg.row_px[1]
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: fs.l.retry_px[6]
                    SetKey {
                        id: again
                        anchors.verticalCenter: parent.verticalCenter
                        visible: card.f.retry
                        width: implicitWidth
                        height: fs.l.retry_px[0]
                        lk: fs.lk
                        res: fs.res
                        icon: fs.lk.icons.settings.lists.retry
                        text: fs.retryWord
                        worded: !card.bare
                        can: !fs.readOnly
                        pad: fs.l.retry_px[1]
                        padEnd: fs.l.retry_px[2]
                        gap: fs.l.retry_px[3]
                        textPx: fs.l.retry_px[4]
                        iconPx: fs.l.retry_px[5]
                        ar: fs.ar
                        onClicked: fs.acted(fs.names.acts.retry, card.f.id, "", 0)
                    }
                    SetSwitch {
                        id: flip
                        anchors.verticalCenter: parent.verticalCenter
                        visible: card.f.switch
                        lk: fs.lk
                        res: fs.res
                        row: ({ on: card.f.on, label: card.f.name, value: card.f.value })
                        can: !fs.readOnly
                        ar: fs.ar
                        onClicked: fs.acted(fs.names.acts.feature, card.f.id, "", card.f.on ? 0 : 1)
                    }
                }
            }
        }
    }
    // A status's words in their font.
    component Status: LongLabel {
        font.family: fs.res.fam.ui
        font.pixelSize: fs.l.status_px[0] * fs.wordScale
        font.weight: fs.l.status_weight
    }
    // A line of the name, of the hint and of the status, unhinted as the labels draw them, which the slot must hold.
    FontMetrics {
        id: nameM
        font.hintingPreference: Font.PreferNoHinting
        font.family: fs.res.fam.ui
        font.pixelSize: fs.pg.label_px[0] * fs.wordScale
        font.weight: fs.pg.label_weight
    }
    FontMetrics {
        id: hintM
        font.hintingPreference: Font.PreferNoHinting
        font.family: fs.res.fam.ui
        font.pixelSize: fs.pg.label_px[1] * fs.wordScale
    }
    FontMetrics {
        id: noteM
        font.hintingPreference: Font.PreferNoHinting
        font.family: fs.res.fam.ui
        font.pixelSize: fs.l.status_px[0] * fs.wordScale
        font.weight: fs.l.status_weight
    }
}
