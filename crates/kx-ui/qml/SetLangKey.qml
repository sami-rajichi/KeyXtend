// The language key's designs as cards (mock-up .lkc, langView): each shows the keyboard's own language key in that
// design, a modifier's cap (KeyCap) with the face LangFace draws for it and the layouts the keyboard shows, the chosen
// one lit; a click picks it. One named group for readers, the key's picture unheard, as its texts are Labels.
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: lks

    // The look, the fonts and icons, the row's view, whether it can act, whether its texts are Arabic, and the
    // keyboard's language key view (`st.lang`), or null while none shows, when the caps show no layout.
    required property var lk
    required property var res
    required property var row
    required property bool can
    required property bool ar
    required property var lang

    // The choice at `at` was clicked.
    signal picked(int at)

    readonly property var cd: lk.shape.settings.cards
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    // Dolch's sculpted caps lift the face to their lighter top's middle, as a key's.
    readonly property bool sculpted: lk.look.cap.kind === names.caps.skirt
    readonly property int count: row ? row.choices.length : 0

    spacing: cd.card_px[0]
    Accessible.role: Accessible.Grouping
    Accessible.name: row ? row.label : ""

    Repeater {
        model: lks.row ? lks.row.choices : []
        delegate: SetCard {
            id: card
            required property var modelData
            required property int index
            width: (lks.width - (lks.count - 1) * lks.spacing) / lks.count
            height: lks.height
            lk: lks.lk
            res: lks.res
            name: modelData.label
            line: modelData.line || ""
            lit: modelData.on
            can: lks.can
            ar: lks.ar
            onClicked: lks.picked(index)
            Item {
                width: parent.width
                height: lks.cd.lang_key_px[1]
                KeyCap {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: lks.cd.lang_key_px[0]
                    height: parent.height
                    lk: lks.lk
                    s: 1
                    topColour: lks.p.key_mod
                    skirt: lks.p.skirt ? lks.p.skirt.key_mod : topColour
                    pressed: false
                    hovered: false
                    // What LangFace reads of the key it sits on, as KeyText hands it; the cap hides what slides past.
                    // Sized from the tokens before LangFace is made, so the Cycle design's dots never lay out in no room.
                    Item {
                        id: host
                        readonly property var lk: lks.lk
                        readonly property var res: lks.res
                        readonly property real s: 1
                        readonly property color ink: lks.p.legend_mod
                        readonly property color dot: lks.lk.dot_lit || ink
                        readonly property real lift: lks.sculpted ? lks.lk.look.cap.legend_lift_px : 0
                        readonly property string design: card.modelData.id
                        readonly property var lang: lks.lang
                        readonly property var mv: lks.lk.motion.moves
                        readonly property var amt: lks.lk.motion.amount
                        width: lks.cd.lang_key_px[0]
                        height: lks.cd.lang_key_px[1]
                        clip: true
                        Loader {
                            width: host.width
                            height: host.height
                            active: !!lks.lang
                            sourceComponent: LangFace {
                                host: host
                            }
                        }
                    }
                }
            }
        }
    }
}
