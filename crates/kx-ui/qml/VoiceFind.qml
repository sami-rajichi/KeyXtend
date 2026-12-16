// The find row of Models and Compare (mock-up findRow): the panels' search line over one row of their filter chips,
// All, This PC, then each service on, the chosen one filled and checked. Chips that do not fit page as the lists do,
// the page holding the chosen chip first, and each part keeps its place in Arabic (ADR-0020).
pragma ComponentBehavior: Bound
import QtQuick

Column {
    id: find

    // The panel window, whose look, names and fonts it takes; the hub's find row (`{id, name, hint, said, caret, aimed,
    // chips, chip, none}`).
    required property var host
    required property var seek

    readonly property var lk: host.lk
    readonly property real s: host.s
    readonly property var pn: lk.shape.panel
    readonly property real gap: pn.filter_gap_px * s
    // A check's room in a chip, and each chip's width with it, so choosing one never moves another to a new page.
    readonly property real check: (pn.filter_px[2] + pn.filter_px[3]) * s
    readonly property var wides: {
        const all = [];
        for (let i = 0; i < chips.count; i++) {
            const c = chips.itemAt(i);
            all.push(c ? c.wide : 0);
        }
        return all;
    }
    // The chips' places page by page: one page while they all fit the row, else as many as fit beside the pager.
    readonly property var pages: {
        const whole = wides.reduce((sum, w) => sum + w + gap, -gap);
        const room = whole <= width ? width : width - pagerW - gap;
        const out = [[]];
        let used = -gap;
        wides.forEach((w, i) => {
            if (used + gap + w > room && out[out.length - 1].length > 0) {
                out.push([]);
                used = -gap;
            }
            out[out.length - 1].push(i);
            used += gap + w;
        });
        return out;
    }
    // The pager's width: two square buttons round the page count.
    readonly property real pagerW: (2 * lk.shape.clip.button_px[0] + 2 * pn.pager_gap_px) * s + countW
    // The page count's width: the theme's, or the widest count the chips can page to, as its label draws it (P15).
    readonly property real countW: Math.max(pn.page_px[0] * s, host.ui
        ? Math.ceil(countM.advanceWidth(host.ui.pageText(seek.chips.length, seek.chips.length))) : 0)
    // The chip page a turn showed, or -1 for the one holding the chosen chip.
    property int turned: -1
    readonly property int held: Math.max(0, pages.findIndex(p => p.indexOf(seek.chip) >= 0))
    readonly property int at: turned < 0 ? held : Math.min(turned, pages.length - 1)
    // What a new choice, row of chips or page shows the chosen chip's page again for.
    readonly property string again: JSON.stringify([seek.chip, seek.chips.length, host.view.page])

    // A press that brought the keys back to the line still holding them: its click only aims them, so one click types.
    property bool back: false

    onAgainChanged: turned = -1

    spacing: pn.body_gap_px * s

    // Each press starts clean; the keys coming back to a held line during it marks that press.
    Connections {
        target: find.host
        function onTouched() {
            find.back = false;
        }
        function onAimedChanged() {
            find.back = find.host.aimed && find.seek.aimed;
        }
    }
    // A click aims the keyboard's letters at the line, or lets them go, with the key sound; one whose press
    // brought the keys back only sounds.
    PanelLine {
        id: line
        width: find.width
        said: find.seek.said
        hint: find.seek.hint
        icon: find.lk.icons.clip.search
        search: true
        at: find.seek.caret
        takes: find.seek.aimed && find.host.aimed
        aims: !find.host.asking
        rtl: find.host.ar
        lk: find.lk
        res: find.host.res
        s: find.s
        uid: find.host.res.uid(find.host.names.group, find.host.names.ids.line + find.seek.id)
        onClicked: {
            if (find.back) {
                find.back = false;
                find.host.ui.tapped();
            } else {
                find.host.send(find.host.names.acts.pick, find.seek.id, line.drawn.length);
            }
        }
    }
    Item {
        width: find.width
        height: Math.max(find.pn.filter_px[0], find.lk.shape.clip.button_px[0]) * find.s
        Accessible.role: Accessible.Grouping
        Accessible.name: find.seek.name

        Row {
            anchors.verticalCenter: parent.verticalCenter
            spacing: find.gap
            Repeater {
                id: chips
                // A count, not the list, so each chip stays the same item as new views come and its fill fades.
                model: find.seek.chips.length
                delegate: PanelChip {
                    required property int index
                    readonly property var chip: find.seek.chips[index] || { kind: "", id: "", arg: 0, label: "" }
                    readonly property real wide: width + (shown ? 0 : find.check)
                    visible: (find.pages[find.at] || []).indexOf(index) >= 0
                    anchors.verticalCenter: parent ? parent.verticalCenter : undefined
                    label: chip.label
                    shown: index === find.seek.chip
                    check: find.lk.icons.voice.panel.ticked
                    rtl: find.host.ar
                    move: find.lk.motion.clip.highlight
                    uid: find.host.res.uid(find.host.names.group, find.host.names.ids.chip + index)
                    lk: find.lk
                    res: find.host.res
                    s: find.s
                    onPicked: find.host.press(chip)
                }
            }
        }
        // Back, the chip page's count and Next, shown only while the chips take more than one page.
        Row {
            id: pager
            visible: find.pages.length > 1
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: find.pn.pager_gap_px * find.s
            Turn {
                icon: find.lk.icons.voice.panel.before
                by: -1
                can: find.at > 0
                name: find.host.res.tr("page.back")
                uid: find.host.res.uid(find.host.names.group, find.host.names.ids.chipBack)
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                width: find.countW
                text: pager.visible && find.host.ui ? find.host.ui.pageText(find.at + 1, find.pages.length) : ""
                horizontalAlignment: Text.AlignHCenter
                font.family: find.host.res.fam.ui
                font.pixelSize: find.pn.count_px * find.s
                font.weight: find.pn.count_weight
                color: find.lk.palette.pop_muted
                Accessible.ignored: false
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }
            Turn {
                icon: find.lk.icons.voice.panel.after
                by: 1
                can: find.at < find.pages.length - 1
                name: find.host.res.tr("page.on")
                uid: find.host.res.uid(find.host.names.group, find.host.names.ids.chipOn)
            }
        }
    }

    // A line of the page count, unhinted as its label draws it.
    FontMetrics {
        id: countM
        font.hintingPreference: Font.PreferNoHinting
        font.family: find.host.res.fam.ui
        font.pixelSize: find.pn.count_px * find.s
        font.weight: find.pn.count_weight
    }

    // A square button with its icon alone, which turns the chip page by `by` with the key sound, as panel presses make.
    component Turn: ClipButton {
        required property int by
        required property string name
        anchors.verticalCenter: parent.verticalCenter
        label: ""
        tone: "ghost"
        lk: find.lk
        res: find.host.res
        s: find.s
        Accessible.name: name
        onClicked: {
            find.turned = find.at + by;
            find.host.ui.tapped();
        }
    }
}
