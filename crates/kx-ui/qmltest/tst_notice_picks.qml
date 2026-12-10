// The banner's languages question over the stand-in Ui: the theme's room of languages, each by its own name,
// stand in for Yes beside Later under the words; no text is cut in any language at the narrowest banner, and the
// table's longest names wrap to a new line rather than widen it; a pick answers with its code and closes the question,
// and Later answers No.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "fixtures/settingstranslate.js" as Fix
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    readonly property var uis: ({ en: En, fr: Fr, ar: Ar })
    readonly property point at: Qt.point(20, 30)
    // The longest names in the module's table, each with its code.
    readonly property var longest: [
        { value: "id", name: "Bahasa Indonesia" }, { value: "uk", name: "Українська" },
        { value: "nl", name: "Nederlands" }, { value: "pt", name: "Português" }
    ]

    Component { id: uiC; FakeUi {} }
    Component { id: noteC; Notice {} }

    TestCase {
        name: "notice_picks"
        when: windowShown

        function init() {
            failOnWarning(/./);
        }
        // The banner over a stand-in Ui holding the question in language `tag`, or `asked`, as narrow as the panel, at
        // keyboard size `s` (1).
        function make(tag, asked, s) {
            const ui = createTemporaryObject(uiC, root, { notices: [asked || Fix.asks[tag]] });
            const note = createTemporaryObject(noteC, root, {
                ui: ui, lk: N.lk, res: Board.resOf(N.lk, root.uis[tag]), s: s || 1, widest: N.lk.shape.panel.width_px,
                spot: (w, h) => root.at
            });
            tryVerify(() => note.visible, 2000, "it shows");
            verify(waitForPolish(note), "laid out");
            return note;
        }
        // The banner's buttons a reader meets, line by line, left to right.
        function buttons(note) {
            const all = Board.all(note.contentItem, o => o.visible && o.Accessible.role === Accessible.Button);
            const at = o => o.mapToItem(null, 0, 0);
            return all.sort((a, b) => (at(a).y - at(b).y) || (at(a).x - at(b).x));
        }

        function test_the_languages_stand_in_for_yes_beside_later_data() {
            return ["en", "fr", "ar"].map(t => ({ tag: t }));
        }
        function test_the_languages_stand_in_for_yes_beside_later(data) {
            const ask = Fix.asks[data.tag].ask;
            compare(ask.picks.length, N.lk.shape.notice.picks, "the theme's room");
            const note = make(data.tag);
            compare(buttons(note).map(b => b.Accessible.name), ask.picks.map(p => p.name).concat([ask.no]));
            compare(Board.all(note.contentItem, o => o.visible && o.Accessible.name === ask.yes && o.Accessible.role === Accessible.Button).length, 0, "no plain Yes");
        }

        function test_no_text_is_cut_at_the_narrowest_banner_data() {
            return ["en", "fr", "ar"].map(t => ({ tag: t }));
        }
        function test_no_text_is_cut_at_the_narrowest_banner(data) {
            uncut(make(data.tag), Fix.asks[data.tag]);
        }

        // The table's longest names, which a user's layouts bring in, in place of the question's picks: the fourth
        // alone, then all of them.
        function test_the_longest_names_fit_uncut_within_the_widest_width_data() {
            const rows = t => [1, Fix.asks[t].ask.picks.length].map(n => ({ tag: t + ", " + n + " long", lang: t, n: n }));
            return ["en", "fr", "ar"].reduce((all, t) => all.concat(rows(t)), []);
        }
        function test_the_longest_names_fit_uncut_within_the_widest_width(data) {
            const asked = JSON.parse(JSON.stringify(Fix.asks[data.lang]));
            const picks = asked.ask.picks;
            const long = root.longest.slice(0, data.n);
            asked.ask.picks = picks.slice(0, picks.length - long.length).concat(long);
            const note = make(data.lang, asked);
            uncut(note, asked);
            compare(buttons(note).length, picks.length + 1, "every pick and Later");
        }

        // Off the presets, where sizes are fractional: the picks and Later share one line whenever they fit on it, wrap
        // only when they do not, and a plain question's Yes and Later stay on one line beside the words.
        function test_buttons_wrap_only_when_they_do_not_fit_at_any_size_data() {
            const sizes = [0.8, 0.85, 0.95, 1.05, 1.1, 1.15, 1.3, 1.35, 1.45, 1.55, 1.65, 1.7, 1.8];
            const rows = t => sizes.map(s => ({ tag: t + " at " + s, lang: t, s: s }));
            return ["en", "fr", "ar"].reduce((all, t) => all.concat(rows(t)), []);
        }
        function test_buttons_wrap_only_when_they_do_not_fit_at_any_size(data) {
            const lines = bs => new Set(bs.map(b => Math.round(b.mapToItem(null, 0, 0).y))).size;
            const note = make(data.lang, null, data.s);
            const bs = buttons(note);
            const need = bs.reduce((w, b) => w + b.width, 0) + (bs.length - 1) * note.gap;
            const room = note.widest - 2 * note.side;
            if (need <= room - 1)
                compare(lines(bs), 1, "they fit, so one line: " + need + " of " + room);
            else if (need > room + 1)
                verify(lines(bs) > 1, "they do not fit: " + need + " of " + room);
            const plain = JSON.parse(JSON.stringify(Fix.asks[data.lang]));
            plain.ask.picks = [];
            compare(lines(buttons(make(data.lang, plain, data.s))), 1, "Yes and Later on one line");
        }

        // No text of banner `note`, asking `asked`, is cut or past its edges, it keeps within the widest width, and the
        // picks sit under the words.
        function uncut(note, asked) {
            verify(note.width <= note.widest + 1, "within the widest width: " + note.width);
            const said = Board.all(note.contentItem, o => o.visible && o.font !== undefined && !!o.text);
            compare(said.filter(o => o.truncated || o.contentWidth > o.width + 1).map(o => o.text), [], "none cut");
            const out = o => {
                const p = o.mapToItem(note.contentItem, 0, 0);
                return p.x < 0 || p.y < 0 || p.x + o.width > note.width + 1 || p.y + o.height > note.height + 1;
            };
            compare(said.filter(out).map(o => o.text), [], "inside the banner");
            const words = Board.all(note.contentItem, o => o.visible && o.text === asked.text)[0];
            const top = Math.min(...buttons(note).map(b => b.mapToItem(note.contentItem, 0, 0).y));
            verify(words.mapToItem(note.contentItem, 0, words.height).y <= top, "the picks under the words");
        }

        function test_a_pick_answers_with_its_code_and_later_answers_no() {
            let note = make("en");
            const ask = Fix.asks.en;
            const pick = ask.ask.picks[2];
            mouseClick(buttons(note).find(b => b.Accessible.name === pick.name));
            compare(note.ui.calls, ["pick " + ask.id + " " + pick.value]);
            verify(!note.visible, "the question closes");
            note = make("en");
            mouseClick(buttons(note).find(b => b.Accessible.name === ask.ask.no));
            compare(note.ui.calls, ["answer " + ask.id + " false"]);
        }
    }
}
