// The give-back after a window goes (ADR-0023), which the clipboard panel and Settings share: it waits its delay once
// the window is gone and then asks the Ui object once, a reopen before the delay cancels it, and closes never stack.
// A kept window that hides drops its cached graphics first.
import QtQuick
import QtTest
import "../qml"

Item {
    id: root
    width: 200
    height: 100

    // Stands in for the Ui object, counting the give-backs it was asked for in a log a kept window shares.
    Component {
        id: uiC
        QtObject {
            property int gave: 0
            property var log: []
            function giveBack() {
                gave++;
                log.push("give back");
            }
        }
    }
    // Stands in for a kept window, noting in the Ui stand-in's log when it drops its cached graphics.
    Component {
        id: keptC
        QtObject {
            property bool visible: false
            property var ui: null
            function releaseResources() {
                ui.log.push("release");
            }
        }
    }
    Component { id: giveC; GiveBack {} }

    TestCase {
        name: "give_back"
        when: windowShown

        // A delay no test outlasts, so only the test ends it.
        readonly property int longMs: 600000

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // A give-back over a stand-in, with no window made yet.
        function make() {
            return createTemporaryObject(giveC, root, { ui: createTemporaryObject(uiC, root), interval: longMs });
        }
        // A give-back watching a kept window that shows when `shown`.
        function keeping(shown) {
            const give = make();
            give.kept = createTemporaryObject(keptC, root, { ui: give.ui, visible: shown });
            return give;
        }

        function test_nothing_waits_until_a_made_window_goes() {
            const give = make();
            verify(!give.running, "no window has gone yet");
            give.made = true;
            verify(!give.running, "nor while it is made");
            give.made = false;
            verify(give.running, "the wait starts once it goes");
            compare(give.interval, longMs, "its own delay");
            give.triggered();
            compare(give.ui.gave, 1, "one give-back once the wait ends");
            verify(!give.running);
        }

        function test_a_reopen_before_the_delay_cancels_the_give_back() {
            const give = make();
            give.made = true;
            give.made = false;
            give.made = true;
            verify(!give.running, "the reopen stops the wait");
            compare(give.ui.gave, 0);
            give.made = false;
            verify(give.running, "the next close starts it again");
            give.triggered();
            compare(give.ui.gave, 1, "two closes give back once");
        }

        function test_a_hidden_kept_window_drops_its_graphics_before_the_give_back() {
            const give = keeping(false);
            give.triggered();
            compare(give.ui.log, ["release", "give back"]);
        }

        function test_a_shown_kept_window_keeps_its_graphics() {
            const give = keeping(true);
            give.triggered();
            compare(give.ui.log, ["give back"]);
        }
    }
}
