// P13 memory: Snip's windows go once a snip ends, when no view shows any and no save waits on the system dialog, and
// their memory goes back `[ui] snip_give_back_ms` later; the next snip makes and shields them again before any shows,
// and a snip asked while they go is not lost.
import QtQuick
import QtTest
import "../qml"
import "snipkit.js" as Kit
import "fixtures/snip.js" as Snip

Item {
    id: root
    width: 200
    height: 100

    Component {
        id: appC
        App {
            // The hub loads Snip's texts with the keyboard's.
            ui: FakeUi {
                texts: Kit.lang("en").texts
            }
            keyboard: FakeKeyboard {}
            snip: FakeSnip {}
        }
    }
    Component { id: namesC; SnipNames {} }

    TestCase {
        name: "snip_free"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // The app over fresh stand-ins, once its keyboard shows.
        function make() {
            const app = createTemporaryObject(appC, root);
            tryVerify(() => app.face.visible, 2000, "the keyboard shows");
            return app;
        }
        // A snip's strip shows, its windows made; they are returned.
        function snips(app) {
            app.snip.page = Kit.view("strip");
            verify(!!app.snips.item, "made");
            tryVerify(() => app.snips.item.strip.strip.visible, 2000, "the strip shows");
            return app.snips.item;
        }

        function test_a_view_rests_when_none_shows_and_no_save_waits() {
            const names = createTemporaryObject(namesC, root);
            verify(names.rests(null) && names.rests(Kit.view("idle")), "idle");
            verify(!names.rests(Kit.view("strip")) && !names.rests(Kit.view("note")), "a stage or a note shows");
            verify(!names.rests(Kit.view("idle", { low: true })), "a save waits on the system dialog");
            verify(!names.rests(Kit.view("idle", { frozen: Kit.view("low").frozen })), "frozen screens show");
        }

        // Frozen screens are Snip's windows too, so the one rule that keeps the windows also makes them.
        function test_frozen_screens_alone_make_the_windows_and_keep_them() {
            const names = createTemporaryObject(namesC, root);
            const frozen = Kit.view("idle", { frozen: Kit.view("low").frozen });
            verify(frozen.frozen.length > 0 && names.shows(frozen), "they show");
            const app = make();
            app.snip.page = frozen;
            verify(!!app.snips.item, "made");
            tryCompare(app.snips.item.overlays, "count", frozen.frozen.length, 2000, "a window per frozen screen");
            app.snips.drop();
            verify(!!app.snips.item, "kept while they show");
        }

        function test_the_windows_go_once_the_snip_ends_and_the_next_snip_makes_and_shields_them_again() {
            const app = make();
            const first = snips(app);
            const shields = app.snip.heard("shield").length;
            app.snip.page = Kit.view("idle");
            verify(app.snips.item === first, "kept while the read that ended it returns");
            tryVerify(() => !app.snips.item, 2000, "then they go");
            app.snip.calls = [];
            snips(app);
            verify(app.snips.item !== first, "made again");
            const calls = app.snip.calls;
            compare(app.snip.heard("shield").length, shields, "each capture window shielded again as it is made");
            const read = calls.findIndex(c => c.fit !== undefined);
            verify(read > 0, "the view reached them");
            verify(calls.slice(read).every(c => c.shield === undefined && c.make === undefined), "after every make");
        }

        function test_their_memory_goes_back_after_the_setting_unless_the_next_snip_comes_first() {
            const app = make();
            snips(app);
            const give = app.snips.give;
            verify(!give.running, "nothing waits while they are made");
            app.snip.page = Kit.view("idle");
            tryVerify(() => !app.snips.item, 2000, "they go");
            verify(give.running, "the wait starts");
            compare(give.interval, app.face.cfg.snipGiveBackMs, "[ui] snip_give_back_ms");
            snips(app);
            verify(!give.running, "the next snip stops it");
            app.snip.page = Kit.view("idle");
            tryVerify(() => !app.snips.item && give.running, 2000);
            give.triggered();
            compare(app.ui.calls.filter(c => c === "giveBack"), ["giveBack"], "one give-back");
        }

        function test_a_save_on_the_system_dialog_or_a_note_keeps_them() {
            const app = make();
            const made = snips(app);
            for (const v of [Kit.view("idle", { low: true }), Kit.view("note")]) {
                app.snip.page = v;
                app.snips.drop();
                verify(app.snips.item === made, "kept");
            }
            app.snip.page = Kit.view("idle");
            app.snips.drop();
            verify(!app.snips.item, "they go once it rests");
        }

        // A snip asked before the windows go keeps them; one asked once they went makes them again, and the windows
        // going read no more views meanwhile.
        function test_a_snip_asked_while_they_go_is_not_lost() {
            const app = make();
            const made = snips(app);
            app.snip.page = Kit.view("idle");
            app.snip.page = Kit.view("strip");
            app.snips.drop();
            verify(app.snips.item === made, "kept for the snip asked before they went");
            tryVerify(() => made.strip.strip.visible, 2000, "which shows");
            app.snip.page = Kit.view("idle");
            app.snips.drop();
            verify(!app.snips.item, "gone");
            app.snip.page = Kit.view("strip");
            verify(!!app.snips.item && app.snips.item !== made, "the snip asked once they went makes them again");
            compare(made.stage, "idle", "the windows going read no more views");
            tryVerify(() => app.snips.item.strip.strip.visible, 2000, "and shows");
        }
    }
}
