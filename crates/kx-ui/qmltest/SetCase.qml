// What the Settings row tests share: the window over a stand-in Settings object that records each act, in a language
// and a look, its controls by what readers hear, and the check that its texts fit. Any warning fails a test.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "setkit.js" as Kit
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N

TestCase {
    id: kase

    // The item the windows are made under.
    required property Item host

    readonly property var uis: ({ en: En, fr: Fr, ar: Ar })
    readonly property var roles: [Accessible.Button, Accessible.RadioButton, Accessible.CheckBox]
    readonly property SetNames names: SetNames {}
    property Component setC: Component {
        FakeSettings {}
    }
    property Component kbC: Component {
        FakeKeyboard {}
    }
    property Component winC: Component {
        SettingsWindow {}
    }
    // The bundled fonts, loaded once as the app loads them, so a run alone draws as a whole run does on any system.
    property var bundled: []

    when: windowShown

    function initTestCase() {
        bundled = Board.loadFonts(host);
        tryVerify(() => Board.loaded(bundled), 5000, "the bundled fonts load");
    }
    function init() {
        failOnWarning(/./);
    }
    // The window in language `tag` with look `lk` (Native light by default) and `rows` slots a page (`[ui] page_rows`
    // by default), shown, and its stand-in.
    function opened(tag, lk, rows) {
        const look = lk || N.lk;
        const settings = createTemporaryObject(setC, host, { lang: tag });
        const kb = createTemporaryObject(kbC, host, { pointer: null });
        const props = { settings: settings, keyboard: kb, lk: look, res: Board.resOf(look, uis[tag]), pollMs: 10, pageRows: rows || En.settings.pageRows, tips: En.settings.tips };
        const win = createTemporaryObject(winC, host, props);
        settings.win = win;
        win.ask();
        tryVerify(() => win.visible, 2000, "it shows");
        return [win, settings];
    }
    // Shows view `v` in `win`, drawn.
    function show(win, v) {
        win.view = v;
        verify(waitForPolish(win), "laid out");
    }
    // Whether `o` is a shown part a reader hears, of role `role` or any control's.
    function heard(o, role) {
        return o.visible && !o.Accessible.ignored && (role === undefined ? roles.indexOf(o.Accessible.role) >= 0 : o.Accessible.role === role);
    }
    // The one shown part in `win` named `name`, of reader role `role`, or any control's.
    function control(win, name, role) {
        const hits = Kit.all(win.contentItem, o => heard(o, role) && o.Accessible.name === name);
        compare(hits.length, 1, name);
        return hits[0];
    }
    // The drawn row showing row view `r`.
    function rowOf(win, r) {
        const hits = Kit.all(win.page, o => o.visible && o.words !== undefined && !!o.row && o.row.key === r.key && o.row.owner === r.owner);
        compare(hits.length, 1, r.key);
        return hits[0];
    }
    // Checks that control `b`, named `what`, shows dimmed, or its keycap does for a whole row, and a click on it
    // asks nothing.
    function dead(settings, b, what) {
        verify(!b.enabled, what + " is off");
        verify(Kit.shade(b) < 1 || Kit.all(b, o => o.visible && o.opacity < 1).length > 0, what + " shows dimmed");
        const n = settings.calls.length;
        mouseClick(b);
        compare(settings.calls.length, n, what + " asks nothing");
    }
    // Checks that no text `win` shows is cut, drawn past its box or out of the window; `at` names the view.
    function fits(win, at) {
        const tol = win.sh.page.fit_px;
        const said = Kit.all(win.contentItem, o => o.visible && o.font !== undefined && !!o.text);
        compare(said.filter(o => o.truncated).map(o => o.text), [], at + ": no text elided");
        compare(said.filter(o => o.contentWidth > o.width + tol).map(o => o.text), [], at + ": within its width");
        const out = said.filter(o => {
            const b = Kit.box(win, o);
            return b.x < -tol || b.y < -tol || b.x + b.w > win.width + tol || b.y + b.h > win.height + tol;
        });
        compare(out.map(o => o.text), [], at + ": inside the window");
    }
}
