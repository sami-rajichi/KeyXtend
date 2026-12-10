// The clipboard panel's give-back (ADR-0023): once its windows are gone, the freed memory goes back after
// `[ui] clip_give_back_ms`; a reopen inside that wait cancels it, and two closes give back once.
import QtQuick
import QtTest
import "../qml"
import "clipkit.js" as Kit
import "fixtures/ui-en.js" as En
import "pointer.js" as Pointer

Item {
    id: root
    width: 200
    height: 100

    Component { id: uiC; FakeUi {} }
    Component { id: kbC; FakeKeyboard {} }
    Component { id: winC; KbWindow {} }

    TestCase {
        name: "clip_give"
        when: windowShown

        // A wait no test outlasts, so only the test ends it, as tst_pressframe ends a press's wait; and a short one.
        readonly property int longMs: 600000
        readonly property int shortMs: 50

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // A shown keyboard window over stand-ins whose give-back waits `ms`, the real pointer passing through it.
        function make(ms) {
            const settings = Object.assign({}, En.settings, { clipGiveBackMs: ms });
            const ui = createTemporaryObject(uiC, root, { settings: settings });
            const win = createTemporaryObject(winC, root, { ui: ui, keyboard: createTemporaryObject(kbC, root) });
            Pointer.through([win]);
            win.visible = true;
            verify(waitForPolish(win), "laid out");
            return win;
        }
        function open(win) {
            win.ui.clipView = Kit.view("en", "list");
            tryVerify(() => !!win.clips && win.clips.pane.visible, 2000, "the panel shows");
        }
        function close(win) {
            win.ui.clipView = null;
            tryVerify(() => win.clips === null, 2000, "the panel goes");
        }
        // How many give-backs QML asked for.
        function gave(win) {
            return win.ui.calls.filter(c => c === "giveBack").length;
        }

        function test_the_give_back_waits_the_setting_once_the_panel_is_gone() {
            const win = make(longMs);
            verify(!win.clipGive.running, "nothing waits before the panel opens");
            open(win);
            verify(!win.clipGive.running, "nor while it shows");
            close(win);
            verify(win.clipGive.running, "the wait starts once its windows are gone");
            compare(win.clipGive.interval, longMs, "[ui] clip_give_back_ms");
            compare(gave(win), 0, "nothing goes back yet");
            win.clipGive.triggered();
            compare(gave(win), 1, "the give-back once the wait ends");
            verify(!win.clipGive.running, "and nothing more waits");
            win.visible = false;
        }

        function test_the_wait_ends_on_its_own() {
            const win = make(shortMs);
            open(win);
            close(win);
            tryVerify(() => gave(win) === 1, 2000, "the give-back after the wait");
            verify(!win.clipGive.running);
            win.visible = false;
        }

        function test_a_reopen_inside_the_wait_cancels_the_give_back() {
            const win = make(longMs);
            open(win);
            close(win);
            open(win);
            verify(!win.clipGive.running, "the reopen stops the wait");
            compare(gave(win), 0);
            win.visible = false;
        }

        function test_two_closes_give_back_once() {
            const win = make(longMs);
            open(win);
            close(win);
            open(win);
            close(win);
            verify(win.clipGive.running, "one wait, from the last close");
            win.clipGive.triggered();
            compare(gave(win), 1);
            verify(!win.clipGive.running, "no second give-back waits");
            win.visible = false;
        }
    }
}
