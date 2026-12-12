// Compare's set texts (Compare texts design, decision 2): a filter chip for each text by its kind title, the picked
// one filled and checked, all on one page that wraps and never scrolls. A tap picks a text; while a run records they
// dim and hold still, the run's own still filled.
pragma ComponentBehavior: Bound
import QtQuick

Flow {
    id: texts

    // The panel window, whose view, look and fonts it takes.
    required property var host

    readonly property var sheet: host.view.sheet
    readonly property var all: sheet.texts || []

    visible: all.length > 0
    spacing: host.lk.shape.panel.filter_gap_px * host.s
    layoutDirection: host.ar ? Qt.RightToLeft : Qt.LeftToRight
    Accessible.role: Accessible.Grouping
    Accessible.name: sheet.list || ""

    Repeater {
        // A count, not the list, so each chip stays the same item as new views come and its fill fades.
        model: texts.all.length
        delegate: PanelChip {
            required property int index
            readonly property var entry: texts.all[index] || { kind: "", id: "", arg: 0, label: "", on: false }
            label: entry.label
            shown: index === texts.sheet.pick
            check: texts.host.lk.icons.voice.panel.ticked
            // Sized in the list's script, as the text it names reads (VoiceRead).
            rtl: texts.host.view.lang.arabic
            move: texts.host.lk.motion.clip.highlight
            uid: texts.host.res.uid(texts.host.names.group, texts.host.names.ids.text + index)
            lk: texts.host.lk
            res: texts.host.res
            s: texts.host.s
            enabled: entry.on
            opacity: entry.on ? 1 : texts.host.lk.shape.panel.off_share
            onPicked: if (entry.on) texts.host.press(entry)
        }
    }
}
