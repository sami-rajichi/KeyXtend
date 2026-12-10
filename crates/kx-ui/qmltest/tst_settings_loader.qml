// A feature's status on Features on or off (P13): while it starts again its loader turns, as the mock-up's
// .stat.run .i does, stands upright once it stops, and holds still with reduced motion; a waiting mark never turns.
import QtQuick
import QtTest
import "fixtures/settingslists.js" as Fix
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-light-reduced.js" as R

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_loader"
        host: root

        // Features on or off in `win`, its first waiting feature starting when `starting`; the drawn status mark.
        function mark(win, starting) {
            const v = Kit.copy(Fix.views.en.features);
            const waits = v.features.find(r => r.retry && r.switch);
            if (starting)
                Object.assign(waits, { starting: true, retry: false, note: Fix.views.en.starting });
            show(win, v);
            return drawn(win, starting);
        }
        // The status mark `win` draws now, a starting one's when `starting`.
        function drawn(win, starting) {
            const lists = win.lk.icons.settings.lists;
            const icon = starting ? lists.starting : lists.waiting;
            const marks = Kit.all(win.page, o => o.visible && o.turning !== undefined && o.icon === icon);
            verify(marks.length > 0, "a status mark shows");
            return marks[0];
        }

        function test_a_starting_loader_turns_with_full_motion() {
            const [win] = opened("en", N.lk);
            const m = mark(win, true);
            verify(m.turning, "it turns");
            // The turn moves on as frames go.
            tryVerify(() => m.rotation > 0, 2000, "it has turned");
        }

        // Once hidden, the loader stops and stands upright again, so it never shows tilted.
        function test_a_loader_that_stops_stands_upright() {
            const [win] = opened("en", N.lk);
            const m = mark(win, true);
            tryVerify(() => m.rotation > 0, 2000, "it has turned");
            win.page.visible = false;
            tryVerify(() => !m.turning, 2000, "it stops");
            compare(m.rotation, 0, "upright");
        }

        // Closed, the window is kept hidden (ADR-0068): the loader stops upright, and turns again at a reopen while the
        // feature still starts, as the hub then serves.
        function test_a_close_stops_the_loader_and_a_reopen_turns_it_again() {
            const [win, settings] = opened("en", N.lk);
            const m = mark(win, true);
            tryVerify(() => m.rotation > 0, 2000, "it has turned");
            settings.page = win.view;
            win.close();
            tryVerify(() => !win.visible, 2000, "it hides");
            tryVerify(() => !m.turning, 2000, "it stops");
            compare(m.rotation, 0, "upright");
            win.ask();
            tryVerify(() => win.visible, 2000, "it shows again");
            const again = drawn(win, true);
            verify(again.turning, "it turns again");
            tryVerify(() => again.rotation > 0, 2000, "it has turned again");
        }

        function test_a_starting_loader_holds_still_with_reduced_motion() {
            const [win] = opened("en", R.lk);
            const m = mark(win, true);
            verify(!m.turning, "still");
            compare(m.rotation, 0);
        }

        function test_a_waiting_mark_never_turns() {
            const [win] = opened("en", N.lk);
            const m = mark(win, false);
            verify(!m.turning);
            compare(m.rotation, 0);
        }
    }
}
