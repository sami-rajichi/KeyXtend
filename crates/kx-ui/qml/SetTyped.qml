// The typed line (mock-up lineView, .lineview, .fld, .chkline, .hintline): a card with the field the KeyXtend keyboard
// types into, after its @ and left to right in every language, with its caret and accent line; under it the live check
// with its icon, in the warning's band when refused, then the hint. Settings takes the focus, so the keyboard's keys
// reach the field; each change goes to the hub, which never logs it, and the field shows the hub's text.
pragma ComponentBehavior: Bound
import QtQuick

Rectangle {
    id: ln

    // The look, the fonts and icons, whether the texts are Arabic, and the hub's typed line.
    required property var lk
    required property var res
    required property bool ar
    required property var typed
    // The field's UI Automation id, which the gates find it by in any language.
    property string uid: ""

    // A change asks the hub to check the text.
    signal acted(string kind, string owner, string key, int arg)

    readonly property var l: lk.shape.settings.lists
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    readonly property real wordScale: ar ? lk.look.arabic_scale : 1
    // The check's words: the card's ink when it passes, else the warning band's.
    readonly property color ink: typed.ok ? p.pop_ink : lk.contrast ? lk.sel_ink : p.warn_ink

    radius: lk.look.key_radius_px
    color: p.pop_bg
    border.width: lk.shape.line.px
    border.color: p.pop_line

    Column {
        x: ln.l.line_px[0]
        y: ln.l.line_px[0]
        width: parent.width - 2 * x
        spacing: ln.l.line_px[1]
        // The field (.fld): the @, the text and its caret, over the accent line; never mirrored.
        Rectangle {
            id: well
            width: parent.width
            height: ln.l.field_px[0]
            radius: ln.lk.look.key_radius_px
            color: ln.p.pop_bg
            border.width: ln.lk.shape.line.px
            border.color: ln.p.pop_line
            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: ln.l.field_px[4]
                color: ln.p.ring
            }
            // Part of the typing field, which G7's ink check reads, so it keeps curves as the field does.
            Label {
                id: at
                x: ln.l.field_px[1]
                anchors.verticalCenter: parent.verticalCenter
                text: ln.typed.at
                font.family: ln.res.fam.ui
                font.pixelSize: ln.l.field_px[3]
                color: ln.p.pop_muted
            }
            // One line, plain text by nature; it shows the hub's text, so a window made again shows what Add would add.
            TextInput {
                id: input
                x: at.x + at.width + ln.l.field_px[2]
                anchors.verticalCenter: parent.verticalCenter
                width: Math.max(0, well.width - x - ln.l.field_px[1])
                text: ln.typed.text
                focus: true
                clip: true
                cursorVisible: true
                horizontalAlignment: TextInput.AlignLeft
                renderType: TextInput.CurveRendering
                font.family: ln.res.fam.ui
                font.pixelSize: ln.l.field_px[3]
                color: ln.p.pop_ink
                cursorDelegate: Rectangle {
                    width: ln.l.field_px[4]
                    color: ln.p.ring
                }
                Accessible.role: Accessible.EditableText
                Accessible.name: ln.typed.name
                Accessible.id: ln.uid
                // Only a change the hub has not seen goes to it.
                onTextChanged: if (input.text !== ln.typed.text) ln.acted(ln.names.acts.type, "", input.text, 0)
                Component.onCompleted: forceActiveFocus()
            }
        }
        // The check (.chkline): its icon and words, in the warning's band when refused.
        Rectangle {
            readonly property bool refused: !ln.typed.ok
            visible: !!ln.typed.check
            width: Math.min(parent.width, check.width + (refused ? 2 * ln.l.check_px[4] : 0))
            height: check.height + (refused ? 2 * ln.l.check_px[3] : 0)
            radius: ln.lk.look.key_radius_px
            color: refused ? ln.p.warn : "transparent"
            Row {
                id: check
                anchors.centerIn: parent
                spacing: ln.l.check_px[1]
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: ln.typed.ok ? ln.lk.icons.settings.lists.ok : ln.lk.icons.settings.lists.bad
                    base: ln.res.icons
                    ext: ln.res.ext
                    px: ln.l.check_px[2]
                    tint: ln.typed.ok ? ln.p.ring : ln.ink
                }
                LongLabel {
                    id: said
                    anchors.verticalCenter: parent.verticalCenter
                    text: ln.typed.check || ""
                    font.family: ln.res.fam.ui
                    font.pixelSize: ln.l.check_px[0] * ln.wordScale
                    font.weight: ln.l.check_weight
                    color: ln.ink
                    Accessible.ignored: false
                    Accessible.role: Accessible.StaticText
                    Accessible.name: text
                    onTextChanged: if (said.text) said.Accessible.announce(said.text)
                }
            }
        }
        // The hint (.hintline): the keyboard's icon and its words.
        Row {
            width: parent.width
            spacing: ln.l.hint_px[1]
            Icon {
                id: board
                anchors.verticalCenter: parent.verticalCenter
                icon: ln.lk.icons.settings.lists.typed
                base: ln.res.icons
                ext: ln.res.ext
                px: ln.l.hint_px[2]
                tint: ln.p.pop_muted
            }
            LongLabel {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - board.width - parent.spacing
                text: ln.typed.hint
                wrapMode: Text.Wrap
                horizontalAlignment: ln.ar ? Text.AlignRight : Text.AlignLeft
                font.family: ln.res.fam.ui
                font.pixelSize: ln.l.hint_px[0] * ln.wordScale
                color: ln.p.pop_muted
            }
        }
    }
}
