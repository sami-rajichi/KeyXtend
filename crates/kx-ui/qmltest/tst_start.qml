// The end of a start over the real App and stand-ins (ADR-0118): the first frame of the keyboard or of its bubble tells
// the Ui object, once, or a turn that leaves neither shown does, and no other window's frame.
import QtQuick
import QtTest
import "../qml"

Item {
    id: root
    width: 200
    height: 100

    // The app over a hub that keeps the keyboard in `kept` and a tray that asks for `tray` pixels.
    Component {
        id: appC
        App {
            id: app
            property var kept: ({ away: false, minimised: false })
            property int tray: 16
            ui: FakeUi {
                mode: app.kept
                trayPixels: app.tray
            }
            keyboard: FakeKeyboard {
                bubble: ({ x: 40, y: 50 })
            }
            settings: FakeSettings {}
        }
    }
    Component { id: spyC; SignalSpy { signalName: "frameSwapped" } }

    TestCase {
        name: "start"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // The app with `props`, before its first turn of the event loop, and each frame its windows draw from then on:
        // whose it was, and how often the start's end was told by then.
        function make(props) {
            const app = createTemporaryObject(appC, root, props || {});
            const frames = [];
            const shadows = { shadow: app.kbGlow, under: app.bubbleGlow };
            const wins = Object.assign({ tray: app.trayPicture, face: app.face, bubble: app.bubble }, shadows);
            for (const name in wins)
                wins[name].frameSwapped.connect(() => frames.push({ name: name, told: told(app) }));
            compare(told(app), 0, "nothing is told as the windows are made");
            return { app: app, frames: frames };
        }
        // How often the Ui object heard that the start is over.
        function told(app) {
            return app.ui.calls.filter(c => c === "drew").length;
        }
        // Waits for the first frame of window `name`; the names of those that drew before it, none of which told.
        function until(run, name) {
            tryVerify(() => run.frames.some(f => f.name === name), 5000, name + " draws");
            const at = run.frames.findIndex(f => f.name === name);
            const before = run.frames.slice(0, at);
            compare(before.filter(f => f.told > 0), [], "told before the frame of " + name);
            compare(run.frames[at].told, 1, "told as " + name + " drew");
            return before.map(f => f.name);
        }
        // Window `win` draws once more.
        function draws(win) {
            const spy = createTemporaryObject(spyC, root, { target: win });
            win.update();
            tryVerify(() => spy.count > 0, 5000, "one more frame");
        }

        function test_the_keyboards_first_frame_tells_once_and_none_before_it() {
            const run = make();
            verify(until(run, "face").includes("tray"), "the tray's picture drew first and told nothing");
            draws(run.app.face);
            run.app.minimise();
            draws(run.app.bubble);
            compare(told(run.app), 1, "once for the whole run");
        }
        function test_with_no_tray_the_keyboards_first_frame_still_tells() {
            const run = make({ tray: 0 });
            verify(!until(run, "face").includes("tray"));
        }
        function test_a_minimised_keyboard_tells_by_its_bubbles_first_frame() {
            const run = make({ kept: { away: true, minimised: true } });
            verify(!until(run, "bubble").includes("face"));
            run.app.ui.showAsked();
            draws(run.app.face);
            compare(told(run.app), 1, "not again as the keyboard comes back");
        }
        // Nothing of the keyboard will draw, so the turn that leaves it away ends the start.
        function test_a_keyboard_left_away_tells_with_no_frame_and_not_again_as_it_first_shows() {
            const run = make({ kept: { away: true, minimised: false } });
            tryVerify(() => told(run.app) === 1, 5000, "told");
            verify(!run.app.face.visible && !run.app.bubble.visible, "nothing shows");
            run.app.ui.showAsked();
            draws(run.app.face);
            compare(told(run.app), 1);
        }
        function test_a_keyboard_module_that_does_not_run_tells_at_once() {
            const run = make();
            run.app.keyboard.board = null;
            run.app.face.redraw(JSON.stringify({ board: true, state: true }));
            tryVerify(() => told(run.app) === 1, 5000, "told");
            verify(!run.app.face.visible && !run.app.bubble.visible, "nothing shows");
        }
        // A snip that hides all of ours as the windows are made again: the keyboard cannot show, so none is waited for.
        function test_a_keyboard_that_a_capture_hides_tells_once() {
            const run = make();
            run.app.ui.mode = { away: false, minimised: false, aside: "hidden" };
            run.app.ui.asideAsked();
            tryVerify(() => told(run.app) === 1, 5000, "told");
            verify(!run.app.face.visible && !run.app.bubble.visible, "nothing shows");
            run.app.ui.mode = { away: false, minimised: false, aside: null };
            run.app.ui.asideAsked();
            draws(run.app.face);
            compare(told(run.app), 1);
        }
        function test_settings_that_draw_before_the_keyboard_tell_nothing() {
            const run = make();
            run.app.settingsWin.open();
            const win = run.app.settingsWin.item;
            win.frameSwapped.connect(() => run.frames.push({ name: "settings", told: told(run.app) }));
            verify(until(run, "face").includes("settings"));
        }
    }
}
