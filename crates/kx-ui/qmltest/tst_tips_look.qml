// A tip after a look change, on G8's churn round: the bubble step, then each theme as a Settings pick lands (its
// settings, look and fonts wakes), then the pointer rests on each key the round hovers as long as G8 rests. Each tip
// shows its wait after its hover and before the pointer leaves; the keyboard's frames are timed as `[ui] frame_log`
// times them, so a late tip names the frames around it.
import QtQuick
import QtTest
import "../qml"
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-dark.js" as Nd
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-et66-dark.js" as Ed
import "../../kx-theme/fixtures/look-dolch-light.js" as D
import "../../kx-theme/fixtures/look-dolch-dark.js" as Dd
import "pointer.js" as Pointer
import "board.js" as Board

Item {
    id: root
    width: 200
    height: 100

    // When the keyboard's tip last showed and hid, and when the keyboard window drew each frame, in ms on one clock.
    property real shownAt: 0
    property real hidAt: 0
    property var frames: []

    Component {
        id: appC
        App {
            ui: FakeUi {}
            keyboard: FakeKeyboard {}
        }
    }
    // Times the tip's shows and hides and the keyboard's frames for the test.
    Component {
        id: clockC
        Item {
            id: clock
            required property Window face
            required property Window tip
            Connections {
                target: clock.face
                function onFrameSwapped() {
                    root.frames.push(Date.now());
                }
            }
            Connections {
                target: clock.tip
                function onVisibleChanged() {
                    if (clock.tip.visible)
                        root.shownAt = Date.now();
                    else
                        root.hidAt = Date.now();
                }
            }
        }
    }
    // G8's rest on a key: the pointer leaves when it ends.
    Timer {
        id: rest
    }

    TestCase {
        id: test
        name: "tipslook"
        when: windowShown

        // The keys G8's churn hovers each round (`[g8] churn_tips`), the themes its round picks, and its rounds.
        readonly property var round: ["bksp", "enter", "shift"]
        readonly property var looks: [Nd.lk, E.lk, Ed.lk, D.lk, Dd.lk, N.lk]
        readonly property int rounds: 2
        // G8 rests on each key the tip's wait and this long (`[g8] churn_tip_ms` in tools/kx-gates/kx-gates-p3.toml).
        readonly property int churnTipMs: 300

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
            root.frames = [];
        }
        // The app over fresh stand-ins with the default wait, its keyboard shown clear of the pointer and timed.
        function make() {
            const app = createTemporaryObject(appC, root);
            Pointer.through([app.face, app.bubble]);
            Pointer.clear(test, app.face);
            createTemporaryObject(clockC, root, { face: app.face, tip: Board.tipOf(app.face) });
            return app;
        }
        // The board key `id` the pointer rests on.
        function keyOf(app, id) {
            return Board.all(app.face.contentItem, o => o.kv !== undefined && o.kv.id === id)[0];
        }
        // Minimises the keyboard to its bubble and brings it back with a click, as the round's bubble step does; like
        // G8, the round goes on once the keyboard's show has settled: it cut itself and ran its guard, which closes tips.
        function bubble(app) {
            const shaped = () => app.keyboard.calls.filter(c => c.startsWith("shape")).length;
            app.keyboard.bubble = { x: 40, y: 50 };
            verify(app.minimise(), "the bubble shows");
            const before = shaped();
            app.bubble.clicked();
            tryVerify(() => app.face.visible && shaped() > before, 2000, "the keyboard came back");
        }
        // Theme `lk` lands as a Settings pick does: the settings, then the look, then its fonts.
        function pick(app, lk) {
            app.ui.settings = Object.assign({}, En.settings);
            app.ui.look = lk;
            app.ui.fontsChanged();
            compare(app.face.lk, lk, "the keyboard took the look");
        }
        // Rests on key `id` as G8 does, the tip's wait and `churnTipMs`: its tip shows after the wait, at most
        // `churnTipMs` late so before the pointer leaves, and stays until then.
        function hover(app, id, at) {
            const [tip, key, wait] = [Board.tipOf(app.face), keyOf(app, id), app.face.cfg.tipMs];
            rest.interval = wait + churnTipMs;
            const moved = Date.now();
            rest.restart();
            mouseMove(key, key.width / 2, key.height / 2);
            // The move hid the last key's tip; only this key's show and hide count.
            [root.shownAt, root.hidAt] = [0, 0];
            tryVerify(() => !rest.running, rest.interval + 2000, at + "the rest ends");
            const late = root.shownAt - moved - wait;
            const drawn = root.frames.filter(f => f >= moved).map(f => f - moved);
            const told = at + late + " ms late; frames at " + drawn.join(", ") + " ms after the hover";
            verify(root.shownAt > 0 && tip.at === key, at + "the tip shows before the pointer leaves; " + told);
            verify(late >= 0, at + "it waits from the hover: " + late);
            verify(late <= churnTipMs, told);
            verify(tip.visible && root.hidAt === 0, at + "it stays while the pointer rests");
        }

        function test_a_tip_after_a_look_change_shows_on_time() {
            const app = make();
            for (let r = 0; r < rounds; r++) {
                bubble(app);
                looks.forEach(lk => pick(app, lk));
                round.forEach(id => hover(app, id, "round " + r + ", " + id + ": "));
                mouseMove(root, 1, 1);
            }
        }
    }
}
