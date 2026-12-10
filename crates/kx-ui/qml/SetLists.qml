// The list sub-pages in the rows' place (P13): Apps that need real key presses, Email endings, Features on or off and
// Translate into, each drawn from its part of the window's view and kept while the next view unloads it, as a row
// keeps its own.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: lists

    // The look, the fonts and icons, the window's view (null before the desk), whether the texts are Arabic, a slot's
    // height and the gap between slots, which the features' cards take, the slots a page holds (`[ui] page_rows`),
    // which a list's rows share, and whether buttons show their tips, which Translate into's strip follows.
    required property var lk
    required property var res
    required property var view
    required property bool ar
    required property bool tips
    property real slot: 0
    property real gap: 0
    property int per: 1
    // The open list's views, kept while the next view unloads them.
    property var apps: null
    property var endings: null
    property var translate: null

    // A click asks the hub for an act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property SetNames names: SetNames {}
    readonly property var v: view || ({})
    readonly property bool featured: !!v.sub && v.sub.id === names.subs.features

    Binding {
        target: lists
        property: "apps"
        value: lists.v.apps
        when: !!lists.v.apps
        restoreMode: Binding.RestoreNone
    }
    Binding {
        target: lists
        property: "endings"
        value: lists.v.endings
        when: !!lists.v.endings
        restoreMode: Binding.RestoreNone
    }
    Binding {
        target: lists
        property: "translate"
        value: lists.v.translate
        when: !!lists.v.translate
        restoreMode: Binding.RestoreNone
    }
    Loader {
        anchors.fill: parent
        active: !!lists.v.apps && !!lists.apps
        sourceComponent: SetApps {
            lk: lists.lk
            res: lists.res
            view: lists.apps
            ar: lists.ar
            per: lists.per
            removeWord: lists.v.names.remove
            readOnly: lists.v.readOnly
            onActed: (kind, owner, key, arg) => lists.acted(kind, owner, key, arg)
        }
    }
    Loader {
        anchors.fill: parent
        active: !!lists.v.endings && !!lists.endings
        sourceComponent: SetEndings {
            lk: lists.lk
            res: lists.res
            view: lists.endings
            ar: lists.ar
            per: lists.per
            removeWord: lists.v.names.remove
            readOnly: lists.v.readOnly
            onActed: (kind, owner, key, arg) => lists.acted(kind, owner, key, arg)
        }
    }
    Loader {
        anchors.fill: parent
        active: lists.featured
        sourceComponent: SetFeatures {
            lk: lists.lk
            res: lists.res
            rows: lists.v.features || []
            ar: lists.ar
            slot: lists.slot
            gap: lists.gap
            readOnly: !!lists.v.readOnly
            retryWord: lists.v.names ? lists.v.names.retry : ""
            onActed: (kind, owner, key, arg) => lists.acted(kind, owner, key, arg)
        }
    }
    Loader {
        anchors.fill: parent
        active: !!lists.v.translate && !!lists.translate
        sourceComponent: SetLangs {
            lk: lists.lk
            res: lists.res
            view: lists.translate
            ar: lists.ar
            per: lists.per
            tips: lists.tips
            name: lists.v.sub ? lists.v.sub.name : ""
            readOnly: !!lists.v.readOnly
            onActed: (kind, owner, key, arg) => lists.acted(kind, owner, key, arg)
        }
    }
}
