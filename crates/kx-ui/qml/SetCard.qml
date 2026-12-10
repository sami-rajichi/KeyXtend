// A card a choice shows as (mock-up .tc, .chk): its picture over its name and line, ringed and ticked while chosen, picked
// by one click at let-go (ADR-0024). Readers hear one radio button named after the choice, its line as the description;
// Arabic flips its texts only.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: card

    // The look, the fonts and icons, the choice's name and the dim line under it, whether it is the chosen one, whether
    // it can act and whether its texts are Arabic.
    required property var lk
    required property var res
    required property string name
    property string line: ""
    property bool lit: false
    property bool can: true
    property bool ar: false
    // Its UI Automation id, when the gates pick it; none otherwise.
    property string uid: ""
    // The picture, laid out over the name in the card's width less its padding.
    default property alias art: art.data
    // The card's face and its tick, for the tests.
    readonly property alias face: face
    readonly property alias tick: tick

    signal clicked

    readonly property var cd: lk.shape.settings.cards
    readonly property var p: lk.palette
    readonly property bool hot: can && area.containsMouse
    readonly property real scale: ar ? lk.look.arabic_scale : 1
    // A hovered card's tint is Highlight in high contrast, so its name takes the selection's ink.
    readonly property color ink: hot ? lk.sel_ink : p.pop_ink

    enabled: can
    opacity: can ? 1 : lk.shape.panel.off_share
    Accessible.role: Accessible.RadioButton
    Accessible.name: name
    Accessible.id: uid
    Accessible.description: line
    Accessible.checkable: true
    Accessible.checked: lit
    Accessible.onPressAction: if (card.can) card.clicked()

    Rectangle {
        id: face
        anchors.fill: parent
        radius: card.lk.look.key_radius_px + card.cd.card_px[3]
        color: card.p.pop_bg
        border.width: card.lit ? card.cd.ring_px : card.lk.shape.line.px
        border.color: card.lit ? card.p.ring : card.p.pop_line
        Hover {
            lk: card.lk
            radius: parent.radius
            tint: card.p.pop_hover
            visible: card.hot
        }
    }
    // The picture over the name and its line (.tg), from the card's top past its padding (.tc). A short card shrinks
    // the picture first, so the texts keep their size, then all of it, so nothing spills or is cut.
    Column {
        id: stack
        // The card's height inside its padding, and what the name and line take with their gaps.
        readonly property real room: card.height - 2 * y
        readonly property real texts: spacing + title.height + (tagline.visible ? spacing + tagline.height : 0)
        x: card.cd.card_px[1]
        y: card.cd.card_px[1]
        width: card.width - 2 * x
        spacing: card.cd.card_px[2]
        scale: implicitHeight > room ? room / implicitHeight : 1
        transformOrigin: Item.Top
        // The picture's place, as tall as the picture drawn at its scale.
        Item {
            width: parent.width
            height: art.implicitHeight * art.scale
            Column {
                id: art
                width: parent.width
                spacing: card.cd.card_px[2]
                scale: implicitHeight > 0 ? Math.max(0, Math.min(1, (stack.room - stack.texts) / implicitHeight)) : 1
                transformOrigin: Item.Top
            }
        }
        LongLabel {
            id: title
            width: parent.width
            topPadding: card.cd.name_px[1]
            text: card.name
            elide: Text.ElideRight
            horizontalAlignment: card.ar ? Text.AlignRight : Text.AlignLeft
            font.family: card.res.fam.ui
            font.pixelSize: card.cd.name_px[0] * card.scale
            font.weight: card.cd.name_weight
            color: card.ink
        }
        LongLabel {
            id: tagline
            visible: card.line !== ""
            width: parent.width
            text: card.line
            wrapMode: Text.Wrap
            maximumLineCount: card.cd.line_lines
            elide: Text.ElideRight
            horizontalAlignment: card.ar ? Text.AlignRight : Text.AlignLeft
            font.family: card.res.fam.ui
            font.pixelSize: card.cd.line_px * card.scale
            color: card.hot ? card.lk.sel_ink : card.p.pop_muted
        }
    }
    // The chosen card's tick, in its top right corner in every language.
    Rectangle {
        id: tick
        visible: card.lit
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.margins: card.cd.check_px[2]
        width: card.cd.check_px[0]
        height: width
        radius: width / 2
        color: card.p.badge_bg
        Icon {
            anchors.centerIn: parent
            icon: card.lk.icons.settings.chosen
            base: card.res.icons
            ext: card.res.ext
            px: card.cd.check_px[1]
            tint: card.p.badge_ink
        }
    }
    // The whole card acts at let-go, wherever the pointer went (ADR-0024).
    Act {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        onActed: if (card.can) card.clicked()
    }
}
