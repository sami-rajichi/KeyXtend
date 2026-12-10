// One keycap on the selection strip (design 4, .d-keys .key): the keyboard's own cap, one key row tall and as wide as
// its legend, with the chip's icon and word, or the tick and done word once clicked; it acts at the press, as keys do.
// Translate wears its target's badge (mock-up .tbadge) and names it in its tip.
pragma ComponentBehavior: Bound
import QtQuick

Item {
    id: sk

    // The keycap as the hub writes it (`{id, word, done, badge, tip}`), whether it was clicked, whether the strip takes
    // clicks, which legend parts show, the look, fonts and icons, size, the key row's height and whether the words are
    // Arabic.
    required property var chip
    required property bool acted
    required property bool live
    required property bool icons
    required property bool words
    required property var lk
    required property var res
    required property real s
    required property real row
    required property bool ar

    // A press on it while the strip takes clicks.
    signal hit
    // The pointer came onto it, with its tip, or left it (empty).
    signal tip(string name, Item at)

    readonly property var sh: lk.shape.chips
    readonly property var look: lk.look
    readonly property var p: lk.palette
    // The cap sits half a gap inside its cell, as a key's does.
    readonly property real inset: look.gap_px * s / 2
    readonly property real gap: icons && words ? sh.icon_gap_px * s : 0
    // What the legend takes: the icon, the gap and the word, as each shows.
    readonly property real need: (icons ? glyph.width : 0) + gap + (words ? word.implicitWidth : 0)
    readonly property bool down: area.pressed && live
    // Dolch's sculpted caps lift the legend to their lighter top's middle, as a key's.
    readonly property real lift: look.cap.kind === "skirt" ? look.cap.legend_lift_px * s : 0
    // A pressed cap's ink in high contrast, else the legend's.
    readonly property color ink: down && p.press_ink ? p.press_ink : p.legend
    // How far its badge reaches past the cap's top corner, and past this keycap's own box; none without a badge.
    readonly property real over: chip.badge ? sh.badge_px[3] * s : 0
    readonly property real reach: Math.max(0, over - inset)
    // Translate's badge, for the tests.
    readonly property alias badge: badge

    width: Math.ceil(need + 2 * (sh.cap_pad_px * s + inset))
    height: row

    Accessible.role: Accessible.Button
    // Readers hear what the cap shows: its done word while ticked; and its tip when that adds to its word, as Translate's
    // target.
    Accessible.name: acted ? chip.done : chip.word
    Accessible.description: chip.tip && chip.tip !== chip.word ? chip.tip : ""
    Accessible.id: res.uid(names.group, chip.id)
    Accessible.onPressAction: if (sk.live) sk.hit()

    SelNames {
        id: names
    }

    // The keyboard's own cap, which sinks at the press and eases back as a key's.
    KeyCap {
        x: sk.inset
        y: sk.inset
        width: sk.width - 2 * sk.inset
        height: sk.height - 2 * sk.inset
        lk: sk.lk
        s: sk.s
        topColour: sk.p.key
        skirt: sk.p.skirt ? sk.p.skirt.key : sk.p.key
        pressed: sk.down
        hovered: sk.live && area.containsMouse

        // Left to right in every language: Arabic flips the text only (ADR-0020).
        Item {
            anchors.centerIn: parent
            anchors.verticalCenterOffset: -sk.lift
            width: sk.need
            height: parent.height

            Icon {
                id: glyph
                visible: sk.icons
                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                icon: (sk.acted ? sk.lk.icons.chips.tick : sk.lk.icons.chips[sk.chip.id]) || ""
                base: sk.res.icons
                ext: sk.res.ext
                px: sk.sh.icon_px * sk.s
                tint: sk.ink
            }
            Label {
                id: word
                visible: sk.words
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                text: sk.acted ? sk.chip.done : sk.chip.word
                font.family: sk.ar ? sk.res.fam.arabic : sk.res.fam.latin
                font.pixelSize: sk.sh.font_px * sk.s * (sk.ar ? sk.look.arabic_scale : 1)
                font.weight: sk.look.legend_weight
                color: sk.ink
            }
        }
    }

    // Translate's target code on the badge's colours, over the cap's top corner on the side the strip ends.
    Rectangle {
        id: badge
        visible: !!sk.chip.badge
        x: sk.width - sk.inset - width + sk.over
        y: sk.inset - sk.over
        width: code.implicitWidth + 2 * sk.sh.badge_px[1] * sk.s
        height: sk.sh.badge_px[0] * sk.s
        radius: height / 2
        color: sk.p.badge_bg
        Label {
            id: code
            anchors.centerIn: parent
            text: sk.chip.badge || ""
            font.family: sk.res.fam.latin
            font.pixelSize: sk.sh.badge_px[2] * sk.s
            font.weight: sk.sh.badge_weight
            color: sk.p.badge_ink
        }
    }

    // It acts at the press, as a key does; where the pointer goes after changes nothing (ADR-0024). Its tip shows while
    // the pointer is on it.
    Act {
        id: area
        anchors.fill: parent
        hoverEnabled: true
        atPress: true
        enabled: sk.live
        onActed: sk.hit()
        onContainsMouseChanged: sk.tip(containsMouse ? sk.chip.tip || "" : "", sk)
    }
}
