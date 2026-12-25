// Start at sign-in on Features and system (P14, ADR-0110): the first row is a switch, one click asks the hub once, and
// each system's note of an off in its own page stands whole in place of the hint in EN, FR and AR.
import QtQuick
import QtTest
import "fixtures/hosts.js" as Hosts
import "fixtures/settings.js" as Fix
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_signin"
        host: root

        // The row's key, as the kernel's page names it, and its note's, the longest it shows.
        readonly property string key: "sign_in"
        readonly property string note: "set-note.sign-in-off"

        function test_the_first_row_is_a_switch_that_asks_once_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        function test_the_first_row_is_a_switch_that_asks_once(data) {
            const [win, settings] = opened(data.tag);
            const v = Kit.showing(data.tag, key, false);
            show(win, v);
            const r = v.rows[0];
            compare([r.key, r.kind, r.on, r.live, r.readOnly], [key, names.kinds.switch, false, true, false]);
            const n = settings.calls.length;
            const b = control(win, r.label, Accessible.Button);
            verify(!b.Accessible.checked, "readers hear it off");
            mouseClick(b);
            compare(settings.calls.slice(n), [Kit.said(Fix.acts.flip, r.owner, key, 0)]);
        }

        function test_each_note_stands_whole_for_the_hint_data() {
            return Kit.langs.reduce((all, t) => all.concat(Object.keys(Hosts.texts[t]).map(h => ({ tag: t + " " + h, lang: t, host: h }))), []);
        }
        function test_each_note_stands_whole_for_the_hint(data) {
            const [win] = opened(data.lang);
            const v = Kit.showing(data.lang, key, false);
            const r = Kit.row(v, key);
            r.note = Hosts.texts[data.lang][data.host][note];
            verify(!!r.note, "a text");
            show(win, v);
            compare(Kit.texts(win.page, r.note).length, 1, "the note shows");
            compare(Kit.texts(win.page, r.hint).length, 0, "in place of the hint");
            compare(rowOf(win, r).Accessible.description, r.note, "readers hear it");
            fits(win, data.tag);
        }
    }
}
