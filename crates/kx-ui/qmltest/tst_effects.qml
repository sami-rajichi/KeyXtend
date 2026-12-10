// The effects' switches as QML takes them from the hub: with `[ui] hold_ring` off the overlay's state carries no ring
// and no burst, so nothing of the ring draws; with `mode_badge` off its badge flag hides the badge while the ring plays;
// and with `tips` off a tip never shows after its wait, a shown one hides at once, and every window's tip follows the
// one flag the settings carry beside the tip time.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "snipkit.js" as Kit
import "fixtures/sel.js" as Sel
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    Component { id: overC; Overlay {} }
    Component { id: spotsC; Spots {} }
    Component { id: tipC; Tip {} }
    Component { id: snipC; FakeSnip {} }
    Component { id: snipAppC; SnipApp {} }
    Component {
        id: appC
        App {
            ui: FakeUi {}
            keyboard: FakeKeyboard {}
        }
    }
    // The window a tip names a button of, shown, and the button.
    Component {
        id: hostC
        Window {
            readonly property Item button: button
            flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
            width: 120
            height: 80
            visible: true
            Item {
                id: button
                width: 40
                height: 30
            }
        }
    }
    // The smallest stand-in screen, as tst_overlay's: its corner at (0, 0), 4000 by 3000 Qt units at ratio 1.
    Component {
        id: screenC
        QtObject {
            property real devicePixelRatio: 1
            property int virtualX: 0
            property int virtualY: 0
            property int width: 4000
            property int height: 3000
        }
    }

    TestCase {
        name: "effects"
        when: windowShown

        // A short wait before a tip shows, so the run is quick.
        readonly property int waitMs: 100
        // A hold's ring at (1000, 800), which plays for a second.
        readonly property var ring: ({ x: 1000, y: 800, afterMs: 0, waveMs: 1000, seq: 1 })

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // The overlay over a stand-in screen, showing `st`.
        function overlay(st) {
            const sc = createTemporaryObject(screenC, root);
            const host = createTemporaryObject(hostC, root, { visible: false });
            const spots = createTemporaryObject(spotsC, root, { win: host, screens: [sc] });
            const res = Board.resOf(N.lk, En);
            return createTemporaryObject(overC, root, { lk: N.lk, res: res, spots: spots, ours: [], st: st });
        }
        // The hub's state: Right-click on, the pointer beside the ring's press, then `extra`.
        function state(extra) {
            const on = { live: true, rclick: true, mode: "rclick", point: { x: 1003, y: 801 } };
            return Object.assign({}, En.assist, on, extra);
        }
        // The ring's parts that draw now: its waves, core, burst ring and dots.
        function drawn(o) {
            return Board.all(o.ring, c => c !== o.ring && c.width > 0 && c.visible && c.opacity > 0);
        }
        // A tip over `host` that waits `waitMs`, shown with tips on as `shows` says.
        function tip(host, shows) {
            const res = Board.resOf(N.lk, En);
            const props = { transientParent: host, lk: N.lk, res: res, ms: waitMs, shows: shows, lift: t => true };
            return createTemporaryObject(tipC, root, props);
        }

        // The hub sends neither a ring nor a burst while the ring is off: a ring under way hides at once, and a fire,
        // whose state then brings only a new seq, draws nothing, where with the ring on the same fire bursts.
        function test_with_the_ring_off_a_hold_and_its_fire_draw_nothing() {
            const lit = overlay(state({}));
            lit.st = state({ burst: { x: 1000, y: 800, seq: 3 }, seq: 3 });
            verify(lit.ring.bursting, "on, a fire bursts");
            const o = overlay(state({ ring: ring }));
            verify(o.ring.waves.running, "a ring under way");
            for (const [step, seq] of [["switched off", 2], ["its fire", 3], ["the next hold", 4], ["its fire", 5]]) {
                o.st = state({ seq: seq });
                verify(!o.ring.busy && !o.ring.bursting, step);
                compare(drawn(o).length, 0, step + ": no part draws");
            }
            verify(o.badge.shown, "the badge stays");
        }

        // The badge flag off hides the badge, a shown one fading out, while the ring plays, and the window shows only
        // for the ring; on, it shows again.
        function test_with_the_badge_off_the_badge_hides_while_the_ring_plays() {
            const o = overlay(state({ badge: false, ring: ring }));
            verify(o.ring.waves.running && o.visible, "the ring plays");
            verify(!o.badge.shown, "no badge");
            compare(o.badge.opacity, 0);
            o.st = state({ badge: false, seq: 2 });
            verify(!o.visible, "nothing else holds the window up");
            o.st = state({ seq: 3 });
            verify(o.badge.shown && o.visible, "on, it shows");
            tryCompare(o.badge, "opacity", 1, 2000);
            o.st = state({ badge: false, seq: 4 });
            verify(!o.badge.shown, "off again, a shown badge hides");
            tryCompare(o.badge, "opacity", 0, 2000);
        }

        // Both tips wait the same time: once the one with tips on shows, the other's wait has passed too.
        function test_a_tip_with_tips_off_never_shows_and_a_shown_one_hides_at_once() {
            const host = createTemporaryObject(hostC, root);
            const [off, on] = [tip(host, false), tip(host, true)];
            for (const t of [off, on])
                t.hint("Name", host.button);
            tryVerify(() => on.visible, 2000, "on, it shows after its wait");
            verify(!off.visible, "off, it never shows");
            on.shows = false;
            verify(!on.visible, "turned off, a shown tip hides at once");
            off.shows = true;
            verify(!off.visible, "turned on, none shows before the next hover");
            off.hint("Name", host.button);
            tryVerify(() => off.visible, 2000, "the next hover shows it");
        }

        // The keyboard's, the bubble's and the selection strip's tips (Translate's among them) follow the flag live; the
        // strip is made at its first strip (P13 memory).
        function test_every_windows_tip_follows_the_one_flag() {
            const app = createTemporaryObject(appC, root);
            tryVerify(() => app.face.visible, 2000, "the keyboard shows");
            app.ui.selView = JSON.parse(JSON.stringify(Sel.views.en.both));
            const shows = () => [app.face, app.bubble, app.strip.chips].map(w => Board.tipOf(w).shows);
            compare(shows(), [true, true, true], "on, as the hub starts");
            app.ui.settings = Object.assign({}, En.settings, { tips: false });
            compare(shows(), [false, false, false], "off");
            app.ui.settings = En.settings;
            compare(shows(), [true, true, true], "on again");
        }

        // Snip's windows take the flag from Snip's object: its strip's tip follows it.
        function test_snips_tips_follow_the_flag() {
            const snip = createTemporaryObject(snipC, root);
            const props = { snip: snip, lk: N.lk, res: Kit.resOf(N.lk, "en"), tips: false };
            const app = createTemporaryObject(snipAppC, root, props);
            snip.page = Kit.view("length");
            tryVerify(() => app.strip.strip.visible, 2000, "the strip shows");
            compare(Board.tipOf(app.strip.strip).shows, false, "off");
            app.tips = true;
            compare(Board.tipOf(app.strip.strip).shows, true, "on");
        }
    }
}
