// A Voice panel page's list (mock-up .pl and .pager): five row slots on every page, a short page padded so nothing
// jumps, the column heads over Compare's table and its Summary, and the pager beside them, never a scroll bar
// (ADR-0008); an empty History or Summary shows one line with its icon in place of the rows, a find row that finds no
// model one line alone, and the Models page's cloud band takes the slot after its last row.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: listing

    // The panel window, whose view, look, names and row height it takes.
    required property var host

    readonly property var view: host.view
    readonly property var sheet: view.sheet
    readonly property var names: host.names
    readonly property var lk: host.lk
    readonly property real s: host.s
    readonly property var pn: lk.shape.panel
    readonly property real rowH: host.rowH
    readonly property real rowW: frame.width
    readonly property real side: pn.body_pad_px[1] * s
    readonly property bool ticked: sheet.is === names.sheets.results
    readonly property bool headed: ticked || (sheet.is === names.sheets.summary && !sheet.empty)
    // The line in place of the rows: an empty History's or Summary's, or the find row's when it finds no model.
    readonly property string hole: sheet.empty || (sheet.find && sheet.find.none) || ""

    // How many slots a page body of kind `is` fills: every one for the shown kind, none for the rest or an empty listing.
    function slots(is) {
        return sheet.is === is && !sheet.empty ? host.per : 0;
    }
    // Slot `i`'s row, null past the page's end.
    function entry(i) {
        const all = sheet.rows || [];
        return i < all.length ? all[i] : null;
    }

    // A page of rows under the heads, or the pager's or the empty line's height when too few rows to a page cannot
    // hold it.
    height: (pn.body_pad_px[0] + pn.body_pad_px[2]) * s + Math.max((headed ? head.height + pn.row_px[1] * s : 0) + host.pageH, pg.least, hole ? blank.height : 0)

    Item {
        id: frame
        x: listing.side
        y: listing.pn.body_pad_px[0] * listing.s
        // The pager's room stays, so rows keep their width as views change.
        width: listing.width - 2 * listing.side - pg.span
        height: col.y + listing.host.pageH

        VoiceHeads {
            id: head
            visible: listing.headed
            width: parent.width
            ticks: listing.ticked
            list: listing
        }
        Column {
            id: col
            y: listing.headed ? head.height + listing.pn.row_px[1] * listing.s : 0
            width: parent.width
            spacing: listing.pn.row_px[1] * listing.s
            Accessible.role: Accessible.List
            Accessible.name: listing.view.title
            Accessible.id: listing.host.res.uid(listing.names.group, listing.names.ids.list)
            Repeater {
                model: listing.slots(listing.names.sheets.home)
                delegate: VoiceHome { list: listing }
            }
            Repeater {
                id: modelSlots
                model: listing.slots(listing.names.sheets.models)
                delegate: VoiceModels { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.cloud)
                delegate: VoiceCloud { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.device)
                delegate: VoiceDevice { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.running)
                delegate: VoiceRun { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.results)
                delegate: VoiceCompare { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.summary)
                delegate: VoiceSummary { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.history)
                delegate: VoiceHistory { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.options)
                delegate: VoiceOptions { list: listing }
            }
            Repeater {
                model: listing.slots(listing.names.sheets.folders)
                delegate: VoiceFolder { list: listing }
            }
        }
        // The cloud band in the slot after the page's last row (mock-up cloudBand), with its button to the Cloud page;
        // a page with no free slot draws none, so it never covers a row.
        VoiceBand {
            readonly property var lead: listing.sheet.is === listing.names.sheets.models && listing.sheet.band || null
            readonly property int at: (listing.sheet.rows || []).length
            readonly property bool free: at < modelSlots.count
            visible: !!lead && free
            y: col.y + (free ? modelSlots.itemAt(at).y : 0)
            width: parent.width
            height: listing.rowH
            radius: listing.pn.row_px[3] * listing.s
            host: listing.host
            icon: listing.lk.icons.voice.panel.cloud.switch
            text: lead ? lead.text : ""
            name: ""
            alert: false
            button: lead ? lead.button : null
        }
    }
    VoicePager {
        id: pg
        anchors.right: parent.right
        anchors.rightMargin: listing.side
        anchors.verticalCenter: parent.verticalCenter
        host: listing.host
    }
    Column {
        id: blank
        visible: !!listing.hole
        anchors.centerIn: parent
        spacing: listing.pn.body_gap_px * listing.s
        Icon {
            visible: !!listing.sheet.empty
            anchors.horizontalCenter: parent.horizontalCenter
            icon: listing.lk.icons.voice.panel.pages[listing.view.page] || ""
            base: listing.host.res.icons
            ext: listing.host.res.ext
            px: listing.pn.empty_px * listing.s
            tint: listing.lk.palette.pop_muted
        }
        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, listing.width - 2 * listing.side)
            text: listing.hole
            wrapMode: Text.Wrap
            horizontalAlignment: Text.AlignHCenter
            font.family: listing.host.res.fam.ui
            font.pixelSize: listing.pn.title_px * listing.s * (listing.host.ar ? listing.lk.look.arabic_scale : 1)
            color: listing.lk.palette.pop_muted
            Accessible.ignored: false
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
}
