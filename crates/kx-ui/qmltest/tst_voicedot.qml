// The red dot pulses only while its own window shows: a dot in a hidden window, as in Snip's record bar made ahead,
// never ticks, and it pulses once that window shows (P13 idle CPU).
import QtQuick
import QtTest
import "../qml"
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    Component {
        id: winC
        Window {
            readonly property alias dot: dot
            width: 40
            height: 40
            VoiceDot {
                id: dot
                lk: N.lk
                s: 1
            }
        }
    }

    TestCase {
        name: "voicedot"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }

        function test_a_dot_in_a_hidden_window_rests_and_pulses_once_it_shows() {
            const w = createTemporaryObject(winC, root);
            verify(w.dot.visible && w.dot.move.ms > 0, "the dot is visible and its look moves");
            verify(!w.dot.pulsing, "a hidden window's dot never ticks");
            compare(w.dot.opacity, 1, "it rests whole");
            w.visible = true;
            tryVerify(() => w.dot.pulsing, 2000, "it pulses once its window shows");
            w.visible = false;
            verify(!w.dot.pulsing, "and rests again once the window hides");
            compare(w.dot.opacity, 1);
        }
    }
}
