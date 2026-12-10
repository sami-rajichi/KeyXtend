// Email endings (mock-up emailsView): the row's own hint over the endings, each with the at-sign tile and Remove; Add
// opens the typed line, which shows in the list's place.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: ends

    // The look, the fonts and icons, the hub's endings view, whether the texts are Arabic, the rows a page holds, the
    // page's Remove word, and whether a newer version saved the section, so nothing acts (plan edge 4).
    required property var lk
    required property var res
    required property var view
    required property bool ar
    property int per: 1
    property string removeWord: ""
    property bool readOnly: false
    // The typed line's view, kept while the next view unloads it, as a row keeps its own.
    property var typed: null

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var l: lk.shape.settings.lists
    readonly property SetNames names: SetNames {}
    // A row's height: the mock-up's, or less when the page's rows need it to share the room under the line.
    readonly property real rowH: Math.min(l.row_px[0], (height - intro.height - per * l.row_px[1]) / Math.max(1, per))

    Binding {
        target: ends
        property: "typed"
        value: ends.view.typed
        when: !!ends.view.typed
        restoreMode: Binding.RestoreNone
    }
    Column {
        visible: !ends.view.typed
        width: parent.width
        spacing: ends.l.row_px[1]
        SetIntro {
            id: intro
            width: parent.width
            lk: ends.lk
            res: ends.res
            ar: ends.ar
            text: ends.view.line
        }
        Repeater {
            model: ends.view.rows
            delegate: SetItem {
                id: ending
                required property var modelData
                width: parent.width
                height: ends.rowH
                lk: ends.lk
                res: ends.res
                ar: ends.ar
                name: modelData.name
                icon: ends.lk.icons.settings.lists.ending
                label: modelData.label
                can: !ends.readOnly
                removable: true
                removeWord: ends.removeWord
                onRemoved: ends.acted(ends.names.acts.remove, "", ending.modelData.name, 0)
            }
        }
    }
    Loader {
        anchors.fill: parent
        active: !!ends.view.typed && !!ends.typed
        sourceComponent: SetTyped {
            lk: ends.lk
            res: ends.res
            ar: ends.ar
            typed: ends.typed
            uid: ends.res.uid(ends.names.ids.field, ends.names.subs.endings)
            onActed: (kind, owner, key, arg) => ends.acted(kind, owner, key, arg)
        }
    }
}
