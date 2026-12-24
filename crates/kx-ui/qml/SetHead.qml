// The Settings window's header (mock-up .wh): Settings' icon, the grip, the line naming the section, then Minimise and
// Close, with no maximise. Arabic flips its text only, so every part keeps its place.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: head

    // The look, the fonts, icons and texts, the window's view and title, the buttons' names the hub gives before the
    // view, and whether the grip's move runs.
    required property var lk
    required property var res
    required property var view
    required property string title
    property var fallback: ({})
    property bool moving: false

    // A header button was clicked.
    signal grip
    signal minimise
    signal shut

    readonly property var sh: lk.shape.settings
    readonly property var p: lk.palette
    readonly property var names: view ? view.names : fallback
    // The buttons' gate ids.
    readonly property SetNames setNames: SetNames {}

    height: sh.head_px

    // The width the other shown parts leave the line, so a new part never pushes Close off the header.
    function rest() {
        let [used, gaps] = [0, 0];
        for (const c of row.children) {
            if (c !== line && c.visible) {
                used += c.width;
                gaps++;
            }
        }
        return Math.max(0, row.width - used - gaps * row.spacing);
    }

    Row {
        id: row
        anchors.fill: parent
        anchors.leftMargin: head.sh.head_pad_px[0]
        anchors.rightMargin: head.sh.head_pad_px[1]
        spacing: head.sh.head_gap_px

        AppIcon {
            anchors.verticalCenter: parent.verticalCenter
            lk: head.lk
            res: head.res
            px: head.sh.app_px
            gear: true
        }
        HeadButton {
            icon: head.lk.icons.settings.grip
            part: head.setNames.ids.grip
            name: head.names.grip || ""
            lit: head.moving
            onClicked: head.grip()
        }
        // The window's name, then the section's (.wt), read right to left in place in Arabic.
        LongLabel {
            id: line
            anchors.verticalCenter: parent.verticalCenter
            width: head.rest()
            text: head.view ? head.view.header : head.title
            horizontalAlignment: head.view && head.view.rtl ? Text.AlignRight : Text.AlignLeft
            elide: Text.ElideRight
            font.family: head.res.fam.ui
            font.pixelSize: head.sh.title_px
            font.weight: head.sh.title_weight
            // The panels' ink, the keys' legend in every theme and `WindowText` in high contrast, as text on a window.
            color: head.p.pop_ink
        }
        HeadButton {
            icon: head.lk.icons.settings.minimise
            part: head.setNames.ids.minimise
            name: head.names.minimise || ""
            onClicked: head.minimise()
        }
        HeadButton {
            icon: head.lk.icons.settings.close
            part: head.setNames.ids.close
            name: head.names.close || ""
            danger: true
            onClicked: head.shut()
        }
    }

    // A header button (.ib): its icon in the muted ink, the hover tint under the pointer, Close's in the danger red.
    component HeadButton: Item {
        id: hb
        required property string icon
        required property string name
        // Its part of the gate id, in the header's group.
        required property string part
        property bool lit: false
        property bool danger: false
        signal clicked
        readonly property bool hot: area.containsMouse
        // High contrast's hover and lit tints are Highlight, so their ink is the selection's.
        readonly property color ink: danger && hot ? head.p.rec_ink
            : head.lk.contrast && (hot || lit) ? head.lk.sel_ink
            : hot ? head.p.legend
            : lit ? head.p.ring : head.p.legend_2_plate
        anchors.verticalCenter: parent.verticalCenter
        width: head.sh.button_px[0]
        height: head.sh.button_px[1]
        Accessible.role: Accessible.Button
        Accessible.name: name
        Accessible.id: head.res.uid(head.setNames.ids.head, part)
        Accessible.checkable: lit
        Accessible.checked: lit
        Accessible.onPressAction: hb.clicked()
        Hover {
            lk: head.lk
            radius: head.lk.look.key_radius_px
            visible: hb.hot || hb.lit
            tint: hb.danger && hb.hot ? head.p.rec : head.p.pop_hover
        }
        Icon {
            anchors.centerIn: parent
            icon: hb.icon
            base: head.res.icons
            ext: head.res.ext
            px: head.sh.button_px[2]
            tint: hb.ink
        }
        // It acts at let-go, wherever the pointer went (ADR-0024).
        Act {
            id: area
            anchors.fill: parent
            hoverEnabled: true
            onActed: hb.clicked()
        }
    }
}
