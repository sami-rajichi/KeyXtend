// The Settings window made at the first ask and kept (P13, ADR-0068): a close hides it and starts the give-back, and a
// reopen shows that same window where the hub kept it and cancels the give-back.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "setkit.js" as Kit
import "fixtures/settings.js" as Fix
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    Component { id: setC; FakeSettings {} }
    Component { id: kbC; FakeKeyboard {} }
    Component { id: uiC; FakeUi {} }
    Component { id: hostC; SettingsHost {} }
    // A window that cannot build, as its required value is never given.
    Component { id: brokenC; Window { required property int never } }
    Component {
        id: appC
        App {
            ui: FakeUi {}
            keyboard: FakeKeyboard {}
            settings: FakeSettings {}
        }
    }

    TestCase {
        name: "settings_host"
        when: windowShown

        // A wait no test outlasts, so only the test ends it, as tst_clip_give does; and a short one.
        readonly property int longMs: 600000
        readonly property int shortMs: 50

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // A host over stand-ins whose give-back waits `ms`.
        function make(ms) {
            const cfg = Object.assign({}, En.settings, { settingsGiveBackMs: ms || longMs });
            return createTemporaryObject(hostC, root, {
                settings: createTemporaryObject(setC, root),
                keyboard: createTemporaryObject(kbC, root),
                ui: createTemporaryObject(uiC, root),
                lk: N.lk,
                res: Board.resOf(N.lk, En),
                cfg: cfg
            });
        }
        // Asks as the gear key does, until the window shows.
        function ask(host) {
            host.settings.ask();
            tryVerify(() => !!host.item && host.item.visible, 2000, "it shows");
            host.settings.win = host.item;
            return host.item;
        }
        // The window's shown header button named `name`.
        function button(win, name) {
            const hits = Kit.all(win.contentItem, o => o.visible && o.Accessible.role === Accessible.Button && o.Accessible.name === name);
            compare(hits.length, 1, name);
            return hits[0];
        }
        // Clicks Close, then waits as `hidden` does.
        function shut(host) {
            const win = host.item;
            mouseClick(button(win, Fix.shown.en.view.names.close));
            hidden(host, win);
        }
        // Waits until `win` hides and the give-back waits; the host still holds that window.
        function hidden(host, win) {
            tryVerify(() => !win.visible && host.give.running, 2000, "it hides and the wait starts");
            verify(host.item === win, "the same window stays");
        }
        // How many opens and give-backs were asked for.
        function opens(host) {
            return host.settings.calls.filter(c => c === "open").length;
        }
        function gave(host) {
            return host.ui.calls.filter(c => c === "giveBack").length;
        }

        // Edges 8 and 9.
        function test_no_window_until_the_first_ask_and_a_second_brings_it_forward() {
            const host = make();
            verify(!host.item, "no window before an ask");
            const win = ask(host);
            host.settings.ask();
            verify(host.item === win && win.visible, "the same window, brought forward");
            compare(opens(host), 1, "no second open");
        }

        // Edge 6: the writes and the focus go while it shows, then it hides and the host keeps it.
        function test_close_writes_and_gives_the_focus_back_then_hides_and_keeps_it() {
            const host = make();
            const win = ask(host);
            shut(host);
            verify(host.settings.calls.indexOf("close shown") >= 0, host.settings.calls);
            // A loop pass, so a free put off by the close would have run.
            wait(0);
            verify(host.item === win && host.active && !win.visible, "kept, hidden");
        }

        function test_a_close_starts_the_give_back() {
            const host = make();
            ask(host);
            verify(!host.give.running, "nothing waits while it shows");
            shut(host);
            compare(host.give.interval, longMs, "[ui] settings_give_back_ms");
            compare(gave(host), 0, "nothing goes back yet");
            host.give.triggered();
            compare(gave(host), 1, "the give-back once the wait ends");
            verify(!host.give.running);
        }

        function test_the_wait_ends_on_its_own() {
            const host = make(shortMs);
            ask(host);
            shut(host);
            tryVerify(() => gave(host) === 1, 2000, "the give-back after the wait");
        }

        function test_a_reopen_shows_the_same_window_and_cancels_the_give_back() {
            const host = make();
            const win = ask(host);
            shut(host);
            verify(ask(host) === win, "the same window shows again");
            verify(!host.give.running, "the reopen stops the wait");
            compare(opens(host), 2);
            shut(host);
            host.give.triggered();
            compare(gave(host), 1, "two closes give back once");
        }

        // A close from the system, as the taskbar's, is refused, so the window hides the same way.
        function test_a_system_close_hides_it_the_same_way() {
            const host = make();
            const win = ask(host);
            win.close();
            hidden(host, win);
            verify(host.settings.calls.indexOf("close shown") >= 0, host.settings.calls);
        }

        function test_minimise_keeps_the_window() {
            const host = make();
            const win = ask(host);
            mouseClick(button(win, Fix.shown.en.view.names.minimise));
            compare(Kit.last(host.settings), "minimised shown");
            wait(0);
            verify(host.item === win, "the window stays");
            verify(!host.give.running, "nothing goes back");
            host.settings.ask();
            tryVerify(() => win.visibility !== Window.Minimized && win.visible, 2000, "an ask brings it back");
        }

        // Minimised, then closed from its taskbar button, the window opens normal at the next ask, not minimised.
        function test_a_window_closed_while_minimised_reopens_normal() {
            const host = make();
            const win = ask(host);
            mouseClick(button(win, Fix.shown.en.view.names.minimise));
            tryVerify(() => win.visibility === Window.Minimized, 2000, "minimised");
            win.close();
            hidden(host, win);
            verify(ask(host) === win, "the same window");
            compare(win.visibility, Window.Windowed, "normal");
        }

        // The give-back drops the hidden window's cached graphics too, and a reopen draws it again.
        function test_the_give_back_reaches_the_hidden_window_and_a_reopen_draws_it() {
            const host = make();
            const win = ask(host);
            shut(host);
            verify(host.give.kept === win, "the give-back holds the kept window");
            host.give.triggered();
            compare(gave(host), 1, "one give-back");
            let frames = 0;
            const count = () => frames++;
            win.frameSwapped.connect(count);
            verify(ask(host) === win, "the same window");
            tryVerify(() => frames > 0, 2000, "a frame after the reopen");
            win.frameSwapped.disconnect(count);
            verify(Kit.texts(win.contentItem, Fix.shown.en.view.header).length > 0, "drawn");
        }

        // The hub keeps the page and the place, so the kept window reopens on what the hub holds then.
        function test_a_reopen_shows_the_page_and_place_the_hub_kept() {
            const host = make();
            const win = ask(host);
            shut(host);
            const next = Kit.paged("en")[1];
            [host.settings.page, host.settings.spotJson] = [next, JSON.stringify({ x: 120, y: 80 })];
            verify(ask(host) === win, "the same window");
            compare(win.view.page, next.page, "the page");
            verify(Kit.texts(win.contentItem, next.title).length > 0, "drawn");
            fuzzyCompare(win.x, 120 / win.screen.devicePixelRatio, 1);
            fuzzyCompare(win.y, 80 / win.screen.devicePixelRatio, 1);
        }

        // Each ask that finds no window built warns once and throws nothing, and the next ask builds again.
        function test_an_ask_survives_a_window_that_fails_to_build() {
            const host = make();
            const real = host.sourceComponent;
            host.sourceComponent = brokenC;
            for (const asking of [() => host.open(), () => host.settings.ask()]) {
                ignoreWarning(/Required property never was not initialized/);
                ignoreWarning(/the Settings window could not be made/);
                asking();
                verify(!host.item && !host.active, "nothing made");
            }
            compare(opens(host), 0, "the hub hears no open");
            host.sourceComponent = real;
            ask(host);
            compare(opens(host), 1, "the next ask builds it");
        }

        function test_the_app_makes_no_settings_window_until_an_ask_and_keeps_it() {
            const app = createTemporaryObject(appC, root);
            tryVerify(() => app.face.visible, 2000, "the keyboard shows");
            verify(!app.settingsWin.item, "no Settings window at start");
            compare(app.settingsWin.give.interval, app.face.cfg.settingsGiveBackMs, "the wait is the setting");
            app.menu.openSettings();
            tryVerify(() => !!app.settingsWin.item && app.settingsWin.item.visible, 2000, "the tray's row opens it");
            const win = app.settingsWin.item;
            win.shut();
            hidden(app.settingsWin, win);
        }
    }
}
