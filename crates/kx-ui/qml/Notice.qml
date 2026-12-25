// The notice banner above the keyboard (mock-up .toast, with the panel's .btn buttons): one notice at a time, with Try
// again when the app can restart what failed, and OK, or Yes and No when it asks; a question that offers its asker's
// list shows each pick in Yes's place, on a line under the words. It counts the notices still waiting, and never takes
// focus.
pragma ComponentBehavior: Bound
import QtQuick
import "floats.js" as Floats

Window {
    id: note

    // Its hovers only show, so a pointer that rests ends them (cpp/still.h).
    readonly property bool hoverEnds: true

    // The app's Ui object, the look, fonts, icons and texts, the keyboard size, its widest width in Qt units, and
    // where a pop-up of a given size goes: `spot(w, h)` gives a Qt point or null. It never mirrors (ADR-0020).
    required property var ui
    required property var lk
    required property var res
    required property real s
    required property real widest
    required property var spot

    // The notice shown, then those waiting: `{id, text, retry, ask}` each, `ask` being `{yes, no, picks}` or null, and
    // each pick `{value, name}`.
    property var queue: []

    // The banner shows (true) or hides (false); its shadow follows.
    signal showing(bool on)
    // A press landed on the banner, which closes the tray menu; the press still reaches the button.
    signal touched

    // The box whose fade and drop the shadow follows.
    readonly property alias body: body
    readonly property var shown: queue.length > 0 ? queue[0] : null
    readonly property var ask: shown && shown.ask ? shown.ask : null
    // The picks that stand in for Yes; they take a line of their own under the words.
    readonly property var picks: ask && ask.picks ? ask.picks : []
    readonly property bool listed: picks.length > 0
    // Read again when the texts change, as `res` does.
    readonly property string more: queue.length > 1 && res ? ui.moreText(queue.length - 1) : ""
    readonly property var sh: lk.shape.notice
    readonly property var p: lk.palette
    readonly property real radius: lk.look.window_radius_px * sh.radius_share
    readonly property real side: sh.pad_px[1] * s
    readonly property real gap: sh.gap_px * s
    // What the icon, the buttons beside the words, the padding and the gaps take; the words get the rest, up to the
    // widest width.
    readonly property real fixed: 2 * side + icon.width + gap + (listed ? 0 : buttons.width + gap)
    readonly property real wordsW: Math.max(0, Math.min(Math.ceil(Math.max(msgSize.advanceWidth, moreSize.advanceWidth)), widest - fixed))
    // The words' line, and what the picks' lines add under it.
    readonly property real top: Math.max(words.height, icon.height, listed ? 0 : buttons.height)
    readonly property real under: listed ? gap + buttons.height : 0
    // The buttons on one line, summed as the positioner sums them (each width, then a gap, the last width alone) and
    // over the ones it places (shown, with a size), so a line that fits never wraps by rounding.
    readonly property real line: {
        const shown = Array.from(buttons.children).filter(b => b.visible && b.width > 0 && b.height > 0);
        return shown.reduce((w, b, i) => (i > 0 ? w + gap : w) + b.width, 0);
    }

    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus | Floats.free
    title: res.tr("window.notice")
    color: "transparent"
    visible: false
    // Whole units up, as a window's size is whole.
    width: rescale.keep(Math.ceil(Math.max(fixed + wordsW, listed ? buttons.width + 2 * side : 0)))
    height: rescale.keep(Math.ceil(top + under + 2 * sh.pad_px[0] * s))

    // Keeps the size above across display scale changes, and the place over the keyboard on a new scale.
    Rescale {
        id: rescale
        onRatioChanged: Qt.callLater(note.follow)
    }

    Connections {
        target: note.ui
        function onNoticesWaiting() {
            note.take();
        }
        function onTextsChanged() {
            note.retell();
        }
        function onSettingsChanged() {
            note.retell();
        }
    }
    // A banner made again, as after a device loss, shows what the hub still shows before what waits.
    Component.onCompleted: {
        queue = JSON.parse(ui.shownNotices()) || [];
        take();
        if (shown && !visible)
            Qt.callLater(open);
    }
    onWidthChanged: follow()
    onHeightChanged: follow()

    // Takes the notices waiting in the hub and shows the banner.
    function take() {
        const got = JSON.parse(ui.takeNotices()) || [];
        if (got.length === 0)
            return;
        queue = queue.concat(got);
        if (!visible)
            Qt.callLater(open);
    }
    // The keyboard's language changed: each notice in the queue reads again in it.
    function retell() {
        const now = JSON.parse(ui.shownNotices()) || [];
        queue = queue.map(n => now.find(m => m.id === n.id) || n);
    }
    // Places the banner over the keyboard and drops it in.
    function open() {
        if (!shown)
            return;
        place();
        showing(true);
        visible = true;
        drop.restart();
        tell();
    }
    // Places the shown banner again, as the keyboard or the banner moved or changed size.
    function follow() {
        if (visible)
            place();
    }
    // Screen readers hear each notice as it shows, since the banner never takes focus.
    function tell() {
        if (shown)
            body.Accessible.announce(shown.text);
    }
    function place() {
        const at = spot(width, height);
        if (at) {
            x = at.x;
            y = at.y;
        }
    }
    // Closes the shown notice by its main button (`main`) or the other: Yes or No answers one that asks, Try again asks
    // the app to restart what failed, and OK only closes it.
    function answer(main) {
        end(id => ask ? ui.answer(id, main) : main ? ui.retry(id) : ui.dismiss(id));
    }
    // Closes the shown notice by neither button: the hub answers No for a question, unless it may be skipped.
    function skip() {
        end(id => ui.dismiss(id));
    }
    // Answers the shown question with `value`, one of its picks, which stands in for Yes.
    function pick(value) {
        end(id => ui.pick(id, value));
    }
    // Tells the hub by `how` that the shown notice is done: the next one shows in its place, or the banner hides.
    function end(how) {
        if (!shown)
            return;
        how(shown.id);
        queue = queue.slice(1);
        if (shown) {
            Qt.callLater(place);
            drop.restart();
            tell();
        } else {
            visible = false;
            showing(false);
        }
    }

    TextMetrics {
        id: msgSize
        font: msg.font
        text: msg.text
    }
    TextMetrics {
        id: moreSize
        font: count.font
        text: count.text
    }

    Rectangle {
        id: body
        width: note.width
        height: note.height
        radius: note.radius
        color: note.p.pop_bg
        border.width: note.lk.contrast ? note.lk.shape.line.px : 0
        border.color: note.p.pop_line
        Accessible.role: Accessible.AlertMessage
        Accessible.name: note.shown ? note.shown.text : ""
        Accessible.description: note.more
        // A key handed to the banner, which never takes focus: Esc closes the notice.
        Keys.onEscapePressed: note.skip()

        // The app's own icon says whose notice this is.
        AppIcon {
            id: icon
            anchors.left: parent.left
            anchors.leftMargin: note.side
            anchors.verticalCenter: parent.verticalCenter
            anchors.verticalCenterOffset: -note.under / 2
            lk: note.lk
            res: note.res
            px: note.sh.icon_px * note.s
        }
        Column {
            id: words
            anchors.left: icon.right
            anchors.leftMargin: note.gap
            anchors.verticalCenter: parent.verticalCenter
            anchors.verticalCenterOffset: -note.under / 2
            width: note.wordsW
            Label {
                id: msg
                width: parent.width
                text: note.shown ? note.shown.text : ""
                wrapMode: Text.Wrap
                font.family: note.res.fam.ui
                font.pixelSize: note.sh.font_px * note.s
                color: note.p.pop_ink
            }
            Label {
                id: count
                visible: text.length > 0
                width: parent.width
                text: note.more
                font.family: note.res.fam.ui
                font.pixelSize: note.lk.shape.panel.count_px * note.s
                font.weight: note.lk.shape.panel.count_weight
                color: note.p.pop_muted
            }
        }
        // One line beside the words; a question's picks wrap within the widest width rather than widen the banner.
        Flow {
            id: buttons
            width: note.listed ? Math.min(note.line, note.widest - 2 * note.side) : undefined
            anchors.right: parent.right
            anchors.rightMargin: note.side
            anchors.verticalCenter: parent.verticalCenter
            anchors.verticalCenterOffset: note.listed ? (note.top + note.gap) / 2 : 0
            spacing: note.gap
            // Each pick in Yes's place, each by its own name; Yes or Try again; then No or OK.
            Repeater {
                model: note.picks
                delegate: NoticeButton {
                    required property var modelData
                    lk: note.lk
                    res: note.res
                    s: note.s
                    text: modelData.name
                    main: true
                    onClicked: note.pick(modelData.value)
                }
            }
            NoticeButton {
                id: first
                lk: note.lk
                res: note.res
                s: note.s
                visible: !note.listed && (!!note.ask || (!!note.shown && note.shown.retry))
                text: note.ask ? note.ask.yes : note.res.tr("button.retry")
                main: true
                onClicked: note.answer(true)
            }
            NoticeButton {
                lk: note.lk
                res: note.res
                s: note.s
                text: note.ask ? note.ask.no : note.res.tr("button.ok")
                main: !first.visible && !note.listed
                onClicked: note.answer(false)
            }
        }
        PressWatch {
            onTouched: note.touched()
        }
    }

    // The banner drops in (mock-up toastIn).
    ParallelAnimation {
        id: drop
        Tween {
            target: body
            property: "opacity"
            from: 0
            to: 1
            move: note.lk.motion.moves.notice
        }
        Tween {
            target: body
            property: "y"
            from: -note.lk.motion.amount.pop_rise_px
            to: 0
            move: note.lk.motion.moves.notice
        }
    }
}
