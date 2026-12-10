// Windows made over a base type keep the base type's own children while the garbage collector works. Qt 6.11.2's
// step-by-step collection loses some (ADR-0071), so this runs with the README's whole runs; at a Qt upgrade, run it
// without `QV4_GC_TIMELIMIT` before the pin goes (P15).
import QtQuick
import QtTest

Item {
    id: root
    width: 100
    height: 100

    Component {
        id: hostC
        QtObject {
            property GcWin one: GcWin {}
            property GcWin two: GcWin {}
            property GcWin three: GcWin {}
            property GcWin four: GcWin {}
            // Allocates as Qt finishes the host, so a collection begun while making it goes on here.
            property var made: Array.from({ length: 3000 }, (_, i) => ({ i: i, s: "x" + i }))
        }
    }

    TestCase {
        name: "gchole"

        // Live objects that make each collection long enough to take several steps.
        readonly property int held: 300000
        // Rounds, hosts made per round, and throwaway objects before each host, which move where the steps fall.
        readonly property int rounds: 6
        readonly property int hosts: 200
        readonly property int junk: 29750
        property var keep: []

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // Makes a round of hosts with `junk` throwaway objects before each; returns how many windows lost a child.
        function round() {
            const all = [];
            for (let n = 0; n < hosts; n++) {
                const waste = [];
                for (let j = 0; j < junk; j++)
                    waste.push({ j: j });
                all.push(hostC.createObject(root));
                // Qt's loop runs now and then, where collection steps go on too.
                if (n % 4 === 0)
                    wait(0);
            }
            let lost = 0;
            for (const h of all) {
                for (const w of [h.one, h.two, h.three, h.four]) {
                    w.title = "t";
                    if (typeof w.probe().keep !== "function" || !w.heard)
                        lost++;
                }
                h.destroy();
            }
            wait(0);
            return lost;
        }

        function test_windows_over_a_base_type_keep_its_children() {
            keep = Array.from({ length: held }, (_, i) => ({ i: i, t: "s" + i }));
            const lost = Array.from({ length: rounds }, () => round());
            keep = [];
            compare(lost.filter(n => n > 0).length, 0, "rounds that lost a child: " + lost.join(","));
        }
    }
}
