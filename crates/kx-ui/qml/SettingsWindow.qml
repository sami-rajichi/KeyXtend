// The Settings window (P13, design/settings.html Layout A): a normal window in the taskbar, never on top and owned by
// none, the only one of ours that takes the focus (ADR-0064). Its header, rail and page come from the hub's view; it
// opens where the hub places it, at the size it fits wholly in a work area (P15), and gives the focus back as it goes;
// its maker (SettingsHost) makes it at the first ask and keeps it.
pragma ComponentBehavior: Bound
import QtQuick
import "floats.js" as Floats

Window {
    id: win

    // The hub's Settings object, the Keyboard object whose pointer the grip's move follows, the look, the fonts, icons
    // and texts, how often the move follows the pointer, in ms (`[ui] poll_ms`), and the rows a page holds
    // (`[ui] page_rows`).
    required property var settings
    required property var keyboard
    required property var lk
    required property var res
    required property int pollMs
    required property int pageRows
    // Whether buttons show their tips (`[ui] tips`, the flag every tip follows), which Translate into's strip follows.
    required property bool tips
    // The keyboard window, on whose screen the hub opens it; with none, the main screen.
    property var near: null

    // The slots a page holds, as the hub pages them: `pageRows`, or fewer when fewer fit the page (P15).
    property int rows: pageRows
    // The size the hub fits to the work area, in Qt units, the theme's until it answers; and whether the screen or
    // scale changed during a move, so it fits again as the move ends.
    property real wide: sh.size_px[0]
    property real tall: sh.size_px[1]
    property bool stale: false
    // Whether it says its size is fixed, so no window manager maximises it; a test sets it.
    property bool held: Floats.managed
    // The screen it follows, which tests stand in for: a change to the screens, which one it is, its size or the work
    // area (words, so only a new value counts) fits the window again (edge 2), unless it was placed for that area.
    property var display: screen
    readonly property string area: [spots.screens.length, display.name, display.virtualX, display.virtualY, display.width,
        display.height, display.desktopAvailableWidth, display.desktopAvailableHeight].join(" ")
    property string placedIn: ""
    // The title, the header's names and the view as the hub last wrote them; the guard spares the window by that title
    // (ADR-0064).
    property string label: ""
    property var headNames: ({})
    property var view: null
    // Each shipped theme's light and dark picture, which the theme cards draw, and the keyboard's language key view,
    // which the language key's designs show.
    property var looks: ({})
    readonly property var lang: near && near.st ? near.st.lang : null
    readonly property var sh: lk.shape.settings
    readonly property var p: lk.palette
    readonly property SetNames names: SetNames {}
    // The plate, the drawn taskbar icon, the grip's move, the page, where keys reach the window and the wait for the
    // next write, for the tests.
    readonly property alias plate: plate
    readonly property alias picture: picture
    readonly property alias mover: mover
    readonly property alias page: page
    readonly property alias keys: keys
    readonly property alias writes: writes

    // Opens the window where it was, normal even if it was closed while minimised, or brings it forward when it shows
    // (edges 8 and 9): taking the focus raises it.
    function ask() {
        if (!visible) {
            place();
            read();
            relook();
            settings.open();
            showNormal();
            Qt.callLater(drawIcon);
        } else if (visibility === Window.Minimized) {
            showNormal();
        }
        requestActivate();
    }
    // Reads the title, the header's names, the slots a page holds and the view again, and when the next write is due.
    function read() {
        label = settings.title();
        headNames = JSON.parse(settings.head());
        if (!fit())
            view = JSON.parse(settings.view());
        wait();
    }
    // Reads the themes' pictures again, as the window opens and as the system look or the look settings change.
    function relook() {
        looks = JSON.parse(settings.looks()) || ({});
    }
    // Tells the hub the page's room, once laid out, and a note's band; a new count of slots comes with the view paged
    // by it in one step, so rows and slots change together. True when it read the view; nothing at teardown.
    function fit() {
        if (!settings || page.room <= 0)
            return false;
        const held = settings.fit(page.room, page.band);
        if (held === rows)
            return false;
        const v = JSON.parse(settings.view());
        rows = held;
        view = v;
        return true;
    }
    // Where the hub opens it beside the shown keyboard, wholly in a work area, and its size there; centred on its own
    // screen at the theme's size when the hub knows no screen.
    function place() {
        placedIn = area;
        const over = near ? near.spots.beside(NaN)[0] : "null";
        const at = JSON.parse(settings.place(over, sh.size_px[0], sh.size_px[1]));
        wide = at ? at.w : sh.size_px[0];
        tall = at ? at.h : sh.size_px[1];
        if (at) {
            const l = spots.logical(at.x, at.y);
            x = l.x;
            y = l.y;
            return;
        }
        x = screen.virtualX + (screen.width - width) / 2;
        y = screen.virtualY + (screen.height - height) / 2;
    }
    // A new screen, scale or work area fits the window again (edge 2); during a move, once it ends.
    function refit() {
        if (mover.busy)
            stale = true;
        else if (visible)
            place();
    }
    // A new area fits it again, but not the one it was placed for, as on its first show.
    function newArea() {
        if (area !== placedIn)
            refit();
    }
    // Close: the waiting writes go and the focus goes back while the window has it, then the wait for the next write
    // and the click-only note end and it hides, kept for the next ask (edge 6).
    function shut() {
        if (!visible)
            return;
        mover.finish();
        settings.close();
        writes.stop();
        keys.shown = false;
        visible = false;
    }
    // Minimise: the focus goes back while the window has it, then it goes to the taskbar.
    function minimise() {
        mover.finish();
        settings.minimised();
        showMinimized();
    }
    // The user put the window here: the hub keeps the place in physical pixels.
    function keep() {
        const at = spots.physical(x, y);
        settings.moved(Math.round(at.x), Math.round(at.y));
    }
    // A click of `kind` on row `key` of `owner` with `arg`: the hub acts, and a change waits for its write.
    function send(kind, owner, key, arg) {
        if (settings.act(kind, owner, key, arg))
            wait();
    }
    // Asks the hub when the next write is due, and writes then.
    function wait() {
        const ms = settings.waitMs();
        if (ms < 0) {
            writes.stop();
            return;
        }
        writes.interval = ms;
        writes.restart();
    }
    // Draws the app tile at the screen's scale and hands it over as the window's taskbar icon.
    function drawIcon() {
        if (!visible)
            return;
        const side = Math.ceil(picture.side * devicePixelRatio);
        picture.grabToImage(result => settings.setIcon(title, result.image), Qt.size(side, side));
    }

    flags: Qt.Window | Qt.FramelessWindowHint | Qt.WindowMinimizeButtonHint
    transientParent: null
    title: label
    color: "transparent"
    visible: false
    width: rescale.keep(wide)
    height: rescale.keep(tall)
    onAreaChanged: Qt.callLater(newArea)
    onPageRowsChanged: fit()
    onLkChanged: {
        Qt.callLater(drawIcon);
        if (visible)
            relook();
    }
    // A close from the system, as the taskbar's, hides it the same way; refused, so Qt never quits on it.
    onClosing: close => {
        close.accepted = false;
        shut();
    }

    Binding {
        when: win.held
        win.minimumWidth: win.wide
        win.maximumWidth: win.wide
        win.minimumHeight: win.tall
        win.maximumHeight: win.tall
    }
    // Keeps the size above across display scale changes, and fits it again on a new scale.
    Rescale {
        id: rescale
        onRatioChanged: win.refit()
    }
    Spots {
        id: spots
        win: win
    }
    Connections {
        target: win.settings
        function onViewChanged() {
            win.read();
        }
    }
    Timer {
        id: writes
        onTriggered: {
            win.settings.apply();
            win.wait();
        }
    }

    // The taskbar icon's tile, under the plate, so only its grab shows it.
    SettingsIcon {
        id: picture
        anchors.centerIn: parent
        lk: win.lk
        res: win.res
        side: win.sh.icon_px
    }
    // Where keys reach the window: a key that would drive it brings up the click-only note.
    SetClickOnly {
        id: keys
        anchors.fill: parent
        view: win.view

        Rectangle {
            id: plate
            anchors.fill: parent
            radius: win.lk.look.window_radius_px
            color: win.p.plate
            border.width: win.lk.contrast ? win.lk.shape.line.px : 0
            border.color: win.p.pop_line
            Accessible.role: Accessible.Dialog
            Accessible.name: win.title

            SetHead {
                id: head
                width: parent.width
                lk: win.lk
                res: win.res
                view: win.view
                title: win.title
                fallback: win.headNames
                moving: mover.busy
                onGrip: mover.startMove()
                onMinimise: win.minimise()
                onShut: win.shut()
            }
            Row {
                anchors.top: head.bottom
                anchors.bottom: parent.bottom
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.leftMargin: win.sh.body_px[1]
                anchors.rightMargin: win.sh.body_px[1]
                anchors.bottomMargin: win.sh.body_px[1]
                spacing: win.sh.body_px[0]
                SetRail {
                    height: parent.height
                    lk: win.lk
                    res: win.res
                    items: win.view ? win.view.rail : []
                    onPicked: id => win.send(win.names.acts.section, "", id, 0)
                }
                SetPage {
                    id: page
                    width: parent.width - win.sh.rail_px[0] - parent.spacing
                    height: parent.height
                    lk: win.lk
                    res: win.res
                    view: win.view
                    rows: win.rows
                    tips: win.tips
                    looks: win.looks
                    lang: win.lang
                    board: win.near ? win.near.board : null
                    clickOnly: keys.shown
                    onActed: (kind, owner, key, arg) => win.send(kind, owner, key, arg)
                    // A new band fits once it settles, as the view the fit reads sets the band.
                    onRoomChanged: win.fit()
                    onBandChanged: Qt.callLater(win.fit)
                }
            }
        }
    }
    // The grip's move: one click starts, the window follows the pointer, the next click ends it and keeps the place.
    Mover {
        id: mover
        anchors.fill: parent
        at: Qt.point(win.x, win.y)
        keyboard: win.keyboard
        logical: spots.logical
        pollMs: win.pollMs
        res: win.res
        onMoved: to => {
            win.x = to.x;
            win.y = to.y;
        }
        onEnded: wasMove => {
            if (wasMove)
                win.keep();
            if (win.stale) {
                win.stale = false;
                win.refit();
            }
        }
    }
}
