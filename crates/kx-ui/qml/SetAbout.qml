// The About page's card, its first slot (P14): the app's own icon, its name and its version, and Look now at its end
// where the copy looks for new versions. The whole card then looks, as a row that is one button acts. Readers hear the
// card as a group named after the app, with the version, and Look now as the button in it.
pragma ComponentBehavior: Bound
import QtQuick

Rectangle {
    id: card

    // The look, the fonts and icons, the hub's card, and whether its texts are Arabic.
    required property var lk
    required property var res
    required property var view
    required property bool ar

    // A click asks the hub for Look now's act.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var pg: lk.shape.settings.page
    readonly property var l: lk.shape.settings.lists
    readonly property var sh: lk.shape.settings.about
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    // Look now's row, if the copy has one, and whether it can act.
    readonly property var look: view.look
    readonly property bool can: !!look && look.live && !look.readOnly
    readonly property bool hot: can && area.containsMouse

    function press() {
        if (card.can)
            card.acted(card.names.acts.press, card.look.owner, card.look.key, 0);
    }

    radius: lk.look.key_radius_px
    color: p.pop_bg
    border.width: lk.shape.line.px
    border.color: p.pop_line
    Accessible.role: Accessible.Grouping
    Accessible.name: view.name
    Accessible.description: view.said

    Hover {
        lk: card.lk
        radius: parent.radius
        tint: card.p.pop_hover
        visible: card.hot
    }
    AppIcon {
        id: art
        // Centred over the tiles of the rows below.
        x: card.pg.row_px[0] + (card.l.tile_px[0] - width) / 2
        anchors.verticalCenter: parent.verticalCenter
        lk: card.lk
        res: card.res
        px: card.sh.app_px
    }
    SetWords {
        x: card.pg.row_px[0] + card.l.tile_px[0] + card.pg.row_px[2]
        anchors.verticalCenter: parent.verticalCenter
        width: Math.max(0, (now.visible ? now.x - card.pg.row_px[2] : card.width - card.pg.row_px[1]) - x)
        lk: card.lk
        res: card.res
        ar: card.ar
        slot: card.height
        label: card.view.name
        said: card.view.said
        labelPx: card.sh.name_px
        labelWeight: card.sh.name_weight
        ink: card.hot ? card.lk.sel_ink : card.p.pop_ink
        dim: card.hot ? card.lk.sel_ink : card.p.pop_muted
    }
    // Look now, sized as Try again; its name for readers stays when its word gives way to the version.
    SetKey {
        id: now
        // Its word shows while it leaves the name and version the greater part of the card.
        readonly property bool roomy: wide < card.width / 2 - card.l.tile_px[0]
        visible: !!card.look
        anchors.right: parent.right
        anchors.rightMargin: card.pg.row_px[1]
        anchors.verticalCenter: parent.verticalCenter
        width: implicitWidth
        height: card.l.retry_px[0]
        lk: card.lk
        res: card.res
        uid: card.look ? card.res.uid(card.res.uid(card.names.ids.row, card.look.owner), card.look.key) : ""
        icon: card.look ? card.lk.icons.settings.acts[card.look.action] || "" : ""
        text: card.look ? card.look.label : ""
        worded: roomy
        can: card.can
        pad: card.l.retry_px[1]
        padEnd: card.l.retry_px[2]
        gap: card.l.retry_px[3]
        textPx: card.l.retry_px[4]
        iconPx: card.l.retry_px[5]
        ar: card.ar
        Accessible.description: card.look ? card.look.hint : ""
        onClicked: card.press()
    }
    // The whole card acts at let-go, wherever the pointer went (ADR-0024).
    Act {
        id: area
        anchors.fill: parent
        z: -1
        enabled: card.can
        hoverEnabled: true
        onActed: card.press()
    }
}
