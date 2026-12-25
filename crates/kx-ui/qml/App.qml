// The app's windows over the Ui, Keyboard, QuickFill, Voice, Snip and Settings objects: the keyboard, its minimise
// bubble, the notice banner, the tray menu, the selection strip and the dictation bar, each just above a click-through
// shadow window that owns it and shows first, then the pointer overlay, the scroll outline, Snip's windows, the
// Settings window and the tray icon's picture. The banner, the strip and the bar are made at the first hub state that
// shows each, so each reads null until then.
pragma ComponentBehavior: Bound
import QtQuick

QtObject {
    id: app

    // The hub's Ui, Keyboard, QuickFill, Voice, Snip and Settings objects, or the tests' stand-ins; without the last
    // four no Quick-fill, dictation bar, snip or Settings window shows.
    required property QtObject ui
    required property QtObject keyboard
    property QtObject fill: null
    property QtObject voice: null
    property QtObject snip: null
    property QtObject settings: null
    // The clock in ms for the tray menu and the overlay's reads; tests set their own.
    property var now: () => Date.now()
    // Minimise or Close put the keyboard away; it comes back from the bubble or a second copy's Show.
    property bool away: false
    // Minimise put it away behind the bubble, which comes back when the keyboard module runs again.
    property bool minimised: false
    // Both start as the hub keeps them, so windows made again leave the keyboard as it was; nothing follows before.
    property bool restored: false

    // The UI ended and the tray icon is gone, so the root quits.
    signal done
    // The windows, for the tests.
    readonly property alias face: face
    readonly property alias bubble: bubble
    readonly property Notice notice: noticeGlow ? noticeGlow.notice : null
    readonly property alias menu: trayMenu
    // The banner, the strip and the bar with their shadows, each null until its host makes it.
    readonly property NoticeGlow noticeGlow: noticeHost.item
    readonly property SelStrip strip: stripHost.item
    readonly property VoiceGlow dictation: dictationHost.item
    // The Dictation and Snip keys' names, whose dimmed state the tray menu's rows follow.
    readonly property VoiceNames voiceNames: VoiceNames {}
    readonly property SnipNames snipNames: SnipNames {}

    property AppWakes hub: AppWakes {
        app: app
    }

    property Glow kbGlow: Glow {
        lk: face.lk
        res: face.res
        box: Qt.rect(face.origin.x, face.origin.y, face.drawn.width, face.drawn.height)
        radius: face.lk ? face.lk.look.window_radius_px : 0
        hidden: face.resizing

        KbWindow {
            id: face
            ui: app.ui
            keyboard: app.keyboard
            fill: app.fill
            onMinimise: app.minimise()
            onPutAway: app.hide()
            onRunningChanged: app.follow()
            onTouched: trayMenu.shut()
            // A minimised keyboard placed again puts its bubble back from its new place, and inside a new work area.
            onAtChanged: if (bubble.visible) Qt.callLater(app.rebubble)
            onScreened: Qt.callLater(app.rebubble)
        }
    }
    // Not owned by the keyboard's shadow, so it can show while the keyboard is hidden.
    property Glow bubbleGlow: Glow {
        transientParent: null
        lk: face.lk
        res: face.res
        box: Qt.rect(bubble.x, bubble.y, bubble.width, bubble.height)
        radius: bubble.width / 2

        Bubble {
            id: bubble
            lk: face.lk
            res: face.res
            tipMs: face.cfg.tipMs
            tips: face.cfg.tips
            lift: t => app.keyboard.liftAlone(t)
            onRescaled: Qt.callLater(app.rebubble)
            onClicked: {
                trayMenu.shut();
                app.open();
            }
        }
    }
    // Notices show above the keyboard, or at the bottom of the main screen while it is away.
    property NoticeHost noticeHost: NoticeHost {
        app: app
    }
    // The tray icon's menu: Show keyboard, Dictation, Screen snip, Settings and Quit; a press on any of our windows
    // closes it too.
    property Glow menuGlow: Glow {
        transientParent: null
        lk: face.lk
        res: face.res
        box: Qt.rect(trayMenu.x, trayMenu.y, trayMenu.width, trayMenu.height)
        radius: trayMenu.sh.radius_px
        follow: trayMenu.body

        TrayMenu {
            id: trayMenu
            lk: face.lk
            res: face.res
            graceMs: face.cfg.trayGraceMs
            now: app.now
            spot: (x, y, w, h) => {
                const p = JSON.parse(app.ui.menuAt(x, y, w, h));
                return p ? face.spots.logical(p.x, p.y) : null;
            }
            voiceOff: app.dim(app.voiceNames.key)
            snipOff: app.dim(app.snipNames.key)
            onShowing: on => app.shadow(app.menuGlow, on, trayMenu)
            onShowKeyboard: app.open()
            onOpenVoice: if (app.voice) app.voice.open()
            onOpenSnip: if (app.snip) app.snip.open()
            onOpenSettings: if (app.settings) app.settings.ask()
            onQuitApp: app.ui.quit()
        }
    }
    // The selection strip by the selected text, over its own shadow, which shows while the keyboard is minimised too.
    property SelHost stripHost: SelHost {
        app: app
    }
    // The dictation bar where the hub places it, over its own shadow, which stays while the keyboard hides.
    property VoiceHost dictationHost: VoiceHost {
        app: app
    }
    // The pointer overlay's state as last read: a wake reads it on the event loop's next pass, never on a frame, at
    // most once per `poll_ms`. Only a read lets the next change wake, so the reader stays here, outside the Loader.
    readonly property alias assist: reader.state
    property AssistRead assistRead: AssistRead {
        id: reader
        ui: app.ui
        paceMs: face.cfg ? face.cfg.pollMs : 0
        now: app.now
    }
    // The pointer overlay, made while the hub names a mode or the pad's scroll part and freed once it names neither.
    property Loader pointer: Loader {
        readonly property var st: app.assist
        active: !!face.lk && !!st && (!!st.mode || !!st.scroll)
        sourceComponent: Overlay {
            lk: face.lk
            res: face.res
            st: app.assist
            spots: face.spots
            hush: app.aside.hidden
            ours: [face, bubble, app.notice, trayMenu, app.strip ? app.strip.chips : null, app.dictation ? app.dictation.bar : null, app.dictation && app.dictation.panel ? app.dictation.panel.pane : null, face.panel ? face.panel.list : null, face.clips ? face.clips.pane : null, face.fills ? face.fills.pane : null, app.settingsWin.item]
            // A quiet run: a key's tip and a pop-up's place stay, as the overlay draws nothing over our windows.
            onVisibleChanged: if (visible) face.guardQuiet()
        }
    }
    // The scroll pad's outline around its target, its edge windows made only while the hub names a box.
    property Outline outline: Outline {
        ui: app.ui
        face: face
    }
    // Snip's windows, made at each snip and freed once it ends; a press on one with a line aims the keyboard's letters at
    // Snip.
    property SnipHost snips: SnipHost {
        app: app
    }
    // The Settings window, made at the first ask of the gear key or the tray's Settings row, through the hub, and kept.
    // Not tied to the keyboard, so it stays as it is while the keyboard module starts again (edge 13).
    property SettingsHost settingsWin: SettingsHost {
        settings: app.settings
        keyboard: app.keyboard
        ui: app.ui
        lk: face.lk
        res: face.res
        cfg: face.cfg
        near: face
    }
    // The keyboard steps aside while Snip captures, and comes back.
    property Aside aside: Aside {
        app: app
    }
    // Tells the hub that the start is over.
    property FirstFrame firstFrame: FirstFrame {
        app: app
    }
    // Draws the tray icon's picture in the look and hands it to the Ui object.
    property TrayPicture trayPicture: TrayPicture {
        ui: app.ui
        lk: face.lk
        res: face.res
    }
    // Debug builds only: the app churns through its windows for a memory check when the keyboard object gives a plan.
    property Loader churn: Loader {
        readonly property string plan: app.keyboard.churnPlan ? app.keyboard.churnPlan() : ""
        active: face.ready && plan !== ""
        onActiveChanged: start()
        Component.onCompleted: start()
        // Loads the churn the first time it is on, as the keyboard starts or later.
        function start() {
            if (active && source.toString() === "")
                setSource("Churn.qml", { app: app, plan: JSON.parse(plan) });
        }
    }

    // Shows or hides a pop-up's shadow with it. Pop-up window `top` shows again where it was, so its guard run puts it
    // in front; the bubble's tip hides first, as the keyboard's does.
    function shadow(glow, on, top) {
        glow.visible = on;
        if (!on)
            return;
        bubble.hideTip();
        face.guardRun(top);
    }

    // True while the keyboard's key `id` is dimmed, as the Dictation or Snip key is while its module does not run.
    function dim(id) {
        const k = face.st && face.st.keys ? face.st.keys[id] : null;
        return !!k && !!k.dim;
    }

    // Shows the keyboard over its shadow at its place, once the keyboard module runs.
    function open() {
        away = false;
        minimised = false;
        keep();
        bubble.visible = false;
        bubbleGlow.visible = false;
        if (!face.running)
            return;
        if (!face.placed)
            face.place();
        kbGlow.visible = true;
        face.visible = true;
    }

    // Hides the keyboard and shows the bubble; false when there is nowhere for the bubble, so the keyboard stays. A
    // keyboard not placed yet, as one made again, is placed first, so the bubble goes by where the keyboard keeps it.
    function minimise() {
        face.finish();
        if (!face.placed)
            face.place();
        if (!bubbleTo())
            return false;
        hide(true);
        bubbleGlow.visible = true;
        bubble.visible = true;
        face.guardRun();
        return true;
    }
    // Puts the bubble in a bottom corner of the keyboard's screen (owner's choice); false when there is nowhere for it.
    function bubbleTo() {
        const at = face.bubbleSpot();
        if (!at)
            return false;
        bubble.x = at.x;
        bubble.y = at.y;
        return true;
    }
    // A new display scale left the shown bubble at its old top-left, so it goes back to its corner.
    function rebubble() {
        if (bubble.visible)
            bubbleTo();
    }
    // Hides the keyboard until a second copy's Show, or the bubble when `behind` (Minimise), brings it back; the hub
    // hears the mode once.
    function hide(behind) {
        face.finish();
        away = true;
        minimised = !!behind;
        keep();
        face.visible = false;
        kbGlow.visible = false;
    }
    // The hub keeps the mode for windows made again.
    function keep() {
        ui.keepMode(away, minimised);
    }

    // The keyboard module stopped: everything hides. It runs again: the keyboard shows, or its bubble when minimised
    // (the keyboard if the bubble has nowhere to go), and a closed keyboard stays closed. With neither shown, none of
    // their frames comes, so the start is over.
    function follow() {
        if (!restored)
            return;
        if (!face.running) {
            face.visible = false;
            kbGlow.visible = false;
            bubble.visible = false;
            bubbleGlow.visible = false;
        } else if (!away || (minimised && !minimise())) {
            open();
        }
        if (!face.visible && !bubble.visible)
            firstFrame.tell();
    }

    // After every handler here has run, so the keyboard has its place, it shows, stays away or gets its bubble, as the
    // hub keeps it; the tray icon is drawn once the look is in, and the overlay's state is read once.
    Component.onCompleted: {
        const kept = JSON.parse(ui.modeJson()) || {};
        away = !!kept.away;
        minimised = !!kept.minimised;
        restored = true;
        Qt.callLater(follow);
        Qt.callLater(app.trayPicture.draw);
        Qt.callLater(reader.read);
    }
}
