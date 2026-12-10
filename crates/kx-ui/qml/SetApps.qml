// Apps that need real key presses (mock-up appsView, appsAddView): the line over the list, then each listed app by its
// id with its window's icon while open and Remove; on the Add view, each app open now by its window's title over its id,
// which a click ticks, an app listed already dimmed and saying so. While the apps open now load, the line shows alone;
// a text says when there is none.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: apps

    // The look, the fonts and icons, the hub's apps view, whether the texts are Arabic, the rows a page holds, the
    // page's Remove word, and whether a newer version saved the section, so nothing acts (plan edge 4).
    required property var lk
    required property var res
    required property var view
    required property bool ar
    property int per: 1
    property string removeWord: ""
    property bool readOnly: false

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var l: lk.shape.settings.lists
    readonly property var pg: lk.shape.settings.page
    readonly property SetNames names: SetNames {}
    // A row's height: the mock-up's, or less when the page's rows need it to share the room under the line.
    readonly property real rowH: Math.min(l.row_px[0], (height - intro.height - per * l.row_px[1]) / Math.max(1, per))

    Column {
        width: parent.width
        spacing: apps.l.row_px[1]
        SetIntro {
            id: intro
            width: parent.width
            lk: apps.lk
            res: apps.res
            ar: apps.ar
            text: apps.view.line
        }
        Repeater {
            model: apps.view.rows
            delegate: SetItem {
                id: app
                required property var modelData
                width: parent.width
                height: apps.rowH
                lk: apps.lk
                res: apps.res
                ar: apps.ar
                name: modelData.name
                sub: modelData.sub || ""
                picture: modelData.icon || ""
                icon: apps.lk.icons.settings.lists.app
                label: modelData.label
                tickable: apps.view.adding
                ticked: modelData.ticked
                can: !apps.readOnly && !(apps.view.adding && modelData.listed)
                removable: !apps.view.adding
                removeWord: apps.removeWord
                onClicked: apps.acted(apps.names.acts.app, "", app.modelData.id, 0)
                onRemoved: apps.acted(apps.names.acts.remove, "", app.modelData.id, 0)
            }
        }
        SetIntro {
            width: parent.width
            visible: !!apps.view.empty
            lk: apps.lk
            res: apps.res
            ar: apps.ar
            text: apps.view.empty || ""
            dim: true
        }
    }
}
