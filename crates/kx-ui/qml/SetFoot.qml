// A Settings page's footer (mock-up .pf, settings-scene.js footer()): the note or a left action at the start, the pager
// centred under the page (◀, "1 of 2", ▶, shown with more than one page) and the page's actions at the end, which show
// their icons alone where their words would reach the pager (ADR-0119). It keeps its place whatever the page holds;
// Arabic reads its texts from the right, and the page number keeps Western digits.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: f

    // The look, the fonts and icons, the window's view, and whether its texts are Arabic.
    required property var lk
    required property var res
    required property var view
    required property bool ar
    // A left action that takes the note's place (.lft), and the page's actions at the end (.acts).
    property alias lead: lead.data
    property alias actions: acts.data
    // A key asked for the click-only note, which takes the page's note's place; a newer version's note keeps its own.
    property bool clickOnly: false
    // The pager, for the tests.
    readonly property alias pager: pager

    // Back (by -1) or on (by 1) a page.
    signal turned(int by)

    readonly property var pg: lk.shape.settings.page
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property real gap: pg.foot_px[2]
    readonly property real band: height - pg.foot_px[1]
    // Whether the words of the actions, and of the left one, leave no gap to the pager.
    readonly property bool tight: pager.visible && across(acts) > width - pager.x - pager.width - gap
    readonly property bool tightLead: pager.visible && across(lead) > pager.x - gap
    // The note's room: up to the pager, else up to the actions.
    readonly property real room: (pager.visible ? pager.x : acts.x) - gap
    // The note shown: the click-only one, else the page's.
    readonly property bool keyed: clickOnly && !view.readOnly
    readonly property string said: keyed ? view.clickOnly || "" : view.note
    // Whether the note's words fit its lines beside its icon; else the icon gives them its room (P15).
    readonly property bool marked: !fit.truncated

    // How wide the keys of `row` are with their words.
    function across(row) {
        let sum = -row.spacing;
        for (let i = 0; i < row.children.length; i++) {
            const key = row.children[i];
            if (key.visible && key.wide !== undefined)
                sum += key.wide + row.spacing;
        }
        return sum;
    }

    height: pg.foot_px[0]

    Row {
        id: lead
        y: f.pg.foot_px[1] + (f.band - height) / 2
    }
    // The note (.note): its icon, then its words on two lines at most.
    Row {
        visible: lead.visibleChildren.length === 0 && f.said !== ""
        y: f.pg.foot_px[1] + (f.band - height) / 2
        spacing: f.pg.note_px[2]
        Icon {
            id: mark
            visible: f.marked
            anchors.verticalCenter: parent.verticalCenter
            icon: f.keyed ? f.lk.icons.settings.click_only : f.view.readOnly ? f.lk.icons.settings.newer
                : f.view.noteIcon || f.lk.icons.settings.applies
            base: f.res.icons
            ext: f.res.ext
            px: f.pg.note_px[1]
            tint: f.p.legend_2_plate
        }
        Note {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(0, f.room - (f.marked ? mark.width + parent.spacing : 0))
            color: f.p.legend_2_plate
            Accessible.ignored: false
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
    // The note's words as they set beside its icon, unseen and unheard.
    Note {
        id: fit
        visible: false
        width: Math.max(0, f.room - mark.width - f.pg.note_px[2])
    }
    // The pager (.pager), centred under the page: Back, the page number and on, never beside the rail.
    Row {
        id: pager
        visible: f.view.pages > 1
        anchors.horizontalCenter: parent.horizontalCenter
        y: f.pg.foot_px[1] + (f.band - height) / 2
        spacing: f.pg.pager_px[3]
        Turn {
            uid: f.res.uid(f.names.ids.foot, f.names.ids.previous)
            icon: f.lk.icons.settings.previous
            name: f.view.names.previous
            can: f.view.page > 0
            onClicked: f.turned(-1)
        }
        LongLabel {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(implicitWidth, f.pg.number_px[0])
            text: f.view.pageText
            horizontalAlignment: Text.AlignHCenter
            font.family: f.res.fam.ui
            font.pixelSize: f.pg.number_px[1] * (f.ar ? f.lk.look.arabic_scale : 1)
            font.weight: f.pg.number_weight
            color: f.p.legend_2_plate
            Accessible.ignored: !pager.visible
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
        Turn {
            uid: f.res.uid(f.names.ids.foot, f.names.ids.next)
            icon: f.lk.icons.settings.next
            name: f.view.names.next
            can: f.view.page < f.view.pages - 1
            onClicked: f.turned(1)
        }
    }
    Row {
        id: acts
        anchors.right: parent.right
        y: f.pg.foot_px[1] + (f.band - height) / 2
        spacing: f.gap
    }

    // The note's words (.note) on two lines at most.
    component Note: LongLabel {
        text: f.said
        wrapMode: Text.Wrap
        maximumLineCount: f.pg.hint_lines
        elide: Text.ElideRight
        horizontalAlignment: f.ar ? Text.AlignRight : Text.AlignLeft
        font.family: f.res.fam.ui
        font.pixelSize: f.pg.note_px[0] * (f.ar ? f.lk.look.arabic_scale : 1)
    }
    // A page button (.pgb): a keycap with its chevron alone, named for readers.
    component Turn: SetKey {
        anchors.verticalCenter: parent.verticalCenter
        width: f.pg.pager_px[0]
        height: f.pg.pager_px[1]
        lk: f.lk
        res: f.res
        iconPx: f.pg.pager_px[2]
    }
}
