// The history switch's shortcut example: "For example" then the platform's chord as small keycaps
// before the switch, inside its row and uncut in EN, FR and AR; readers hear it whole; it fades with its row; no other
// row shows one.
import QtQuick
import QtTest
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_chord"
        host: root

        // The row the page file draws as a chord.
        readonly property string key: "history_key"

        // The page in language `tag` that shows the chord row.
        function page(tag) {
            return Kit.showing(tag, key, false) || Kit.showing(tag, key, true);
        }

        function test_the_example_shows_before_the_switch_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        function test_the_example_shows_before_the_switch(data) {
            const [win] = opened(data.tag);
            const v = page(data.tag);
            verify(v, key);
            show(win, v);
            const r = Kit.row(v, key);
            verify(r.chord && r.chord.caps.length > 1, "the hub gives the chord");
            const row = rowOf(win, r);
            const tol = win.sh.page.fit_px;
            const said = [r.chord.lead].concat(r.chord.caps.map(c => c.label));
            for (const s of said) {
                const shown = Kit.texts(row, s);
                verify(shown.length >= 1, s);
                for (const o of shown) {
                    verify(!o.truncated && o.contentWidth <= o.width + tol, s + " is cut");
                    const b = o.mapToItem(row, 0, 0);
                    verify(b.x >= -tol && b.y >= -tol && b.x + o.width <= row.width + tol && b.y + o.height <= row.height + tol, s + " leaves its row");
                }
            }
            const example = Kit.all(row, o => heard(o, Accessible.StaticText) && o.Accessible.name === r.chord.said);
            compare(example.length, 1, "readers hear it whole");
            const sw = control(win, r.label, Accessible.Button);
            verify(example[0].mapToItem(row, example[0].width, 0).x <= sw.mapToItem(row, 0, 0).x + tol, "before its switch");
            verify(row.words.width > 0 && row.words.mapToItem(row, row.words.width, 0).x <= example[0].mapToItem(row, 0, 0).x + tol, "after the row's words");
        }

        function test_readers_hear_the_lead_word_then_the_keys() {
            const [win] = opened("en");
            const v = page("en");
            show(win, v);
            const r = Kit.row(v, key);
            compare(r.chord.lead, "For example");
            compare(r.chord.said, "For example: Win + V");
            const caps = Kit.all(rowOf(win, r), o => o.visible && o.icon !== undefined && o.base !== undefined && o.icon !== "");
            compare(caps.map(o => o.icon), r.chord.caps.filter(c => !!c.icon).map(c => c.icon), "the system key's icon");
        }

        // U1: a row that cannot act fades its example with its switch, as the mock-up fades the whole control.
        function test_the_example_fades_with_its_row() {
            const [win] = opened("en");
            for (const live of [true, false]) {
                const v = page("en");
                Kit.row(v, key).live = live;
                show(win, v);
                const r = Kit.row(v, key);
                const example = Kit.all(rowOf(win, r), o => heard(o, Accessible.StaticText) && o.Accessible.name === r.chord.said);
                compare(example.length, 1, "readers hear it whole");
                const sw = control(win, r.label, Accessible.Button);
                compare(example[0].opacity, live ? 1 : win.lk.shape.panel.off_share, live ? "a live row" : "an off row");
                compare(example[0].opacity, sw.opacity, "with its switch");
            }
        }

        function test_no_other_row_shows_an_example() {
            const [win] = opened("en");
            for (const v of Kit.every("en")) {
                show(win, v);
                const said = v.rows.filter(r => !!r.chord).map(r => r.chord.said);
                const heardAll = Kit.all(win.page, o => heard(o, Accessible.StaticText) && said.indexOf(o.Accessible.name) >= 0);
                compare(heardAll.length, said.length, v.title + " " + v.pageText);
                verify(v.rows.every(r => !r.chord || r.key === key), "only the chord row");
            }
        }
    }
}
