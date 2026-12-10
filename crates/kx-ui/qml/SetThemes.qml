// The Theme row's cards (mock-up .cards, lookView): one per theme the hub lists, each with its keyboard drawn live in
// light and in dark from that theme's own look, the chosen one lit; a click picks it. One named group for readers.
pragma ComponentBehavior: Bound
import QtQuick

Row {
    id: th

    // The look, the fonts and icons, the row's view, whether it can act, whether its texts are Arabic, and each
    // shipped theme's light and dark picture by id (`Settings.looks`).
    required property var lk
    required property var res
    required property var row
    required property bool can
    required property bool ar
    required property var looks

    // The choice at `at` was clicked.
    signal picked(int at)

    readonly property int count: row ? row.choices.length : 0
    readonly property SetNames names: SetNames {}

    spacing: lk.shape.settings.cards.card_px[0]
    Accessible.role: Accessible.Grouping
    Accessible.name: row ? row.label : ""

    Repeater {
        model: th.row ? th.row.choices : []
        delegate: SetCard {
            id: card
            required property var modelData
            required property int index
            // The theme's pictures, or none before the window read them.
            readonly property var pair: th.looks ? th.looks[modelData.id] || null : null
            width: (th.width - (th.count - 1) * th.spacing) / th.count
            height: th.height
            lk: th.lk
            res: th.res
            name: modelData.label
            uid: th.res.uid(th.names.ids.theme, modelData.id)
            line: modelData.line || ""
            lit: modelData.on
            can: th.can
            ar: th.ar
            onClicked: th.picked(index)
            SetMiniBoard {
                visible: !!card.pair
                width: parent.width
                lk: th.lk
                picture: card.pair ? card.pair.light : th.lk
            }
            SetMiniBoard {
                visible: !!card.pair
                width: parent.width
                lk: th.lk
                picture: card.pair ? card.pair.dark : th.lk
            }
        }
    }
}
