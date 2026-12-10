// Texts without bidi marks read in their UI's order (ADR-0022): the space bar's pieces put the language first, a reset
// notice names its settings in order, before the count, a shortcut's tip keeps its keys in order after its name, and an
// Arabic cloud line keeps each Latin run, such as a web address, left to right. Text items give no character places, so
// a twin of the drawn text, with the part to find as a link, shows through `linkAt` where Qt lays that part out.
pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "fixtures/face.js" as Face
import "fixtures/order.js" as Order
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D

Item {
    id: root

    // The largest size the keyboard allows, as the pictures use.
    readonly property real s: Face.sizeMax
    // The UI languages by tag, for their texts and direction.
    readonly property var uis: ({ en: En, fr: Fr, ar: Ar })
    // The space bar's cell on the board.
    readonly property var cell: Face.board.keys.find(k => k.kind === "space")
    // The bundled fonts, from where the texts test lays them out.
    property var bundled: []

    width: Math.max(cell.w * s, N.lk.shape.panel.width_px * s)
    height: Face.board.plate.h * s

    // The space bar alone, in face state `st`.
    Component {
        id: spaceC
        Key {
            kv: Object.assign({}, root.cell, { x: 0, y: 0, w: root.cell.w * root.s, h: root.cell.h * root.s })
            design: Face.board.lang_key
            s: root.s
        }
    }
    // A text as the banner draws its message, in the UI font, on one line as on a wide keyboard, or wrapped. It wraps
    // at the panel's whole width, a little wider than the banner's words (`Notice.wordsW`), so its breaks may differ.
    Component {
        id: noteC
        Label {
            required property var lk
            required property var res
            required property bool wrap
            width: wrap ? lk.shape.panel.width_px * root.s : implicitWidth
            wrapMode: wrap ? Text.Wrap : Text.NoWrap
            font.family: res.fam.ui
            font.pixelSize: lk.shape.notice.font_px * root.s
        }
    }
    // A shortcut's tip as the tip window draws it: one line in the UI font, at the tip's size and weight.
    Component {
        id: tipC
        Label {
            required property var lk
            required property var res
            font.family: res.fam.ui
            font.pixelSize: lk.shape.tip.font_px
            font.weight: lk.shape.tip.weight
        }
    }
    // A twin of a drawn text with one part as a link, so `linkAt` finds where Qt lays that part out.
    Component {
        id: twinC
        Text {
            textFormat: Text.StyledText
            opacity: 0
        }
    }

    TestCase {
        name: "order"
        when: windowShown

        // The bundled fonts load once, for every row.
        function initTestCase() {
            root.bundled = Board.loadFonts(root);
        }
        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
            tryVerify(() => Board.loaded(root.bundled), 5000, "the bundle is laid out by the texts test");
        }
        // `text` safe inside styled text, its no-break spaces kept as such.
        function escaped(text) {
            return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/\u00a0/g, "&nbsp;");
        }
        // Where drawn text `label` lays out `part`, the first time it holds it: as `placeAt`.
        function placeOf(label, part) {
            const at = label.text.indexOf(part);
            verify(at >= 0, JSON.stringify(part) + " is drawn");
            return placeAt(label, at, part.length);
        }
        // Where drawn text `label` lays out its `len` characters from `at`: the first line holding them and the middle
        // of their pixels there.
        function placeAt(label, at, len) {
            const part = label.text.slice(at, at + len);
            const [head, tail] = [label.text.slice(0, at), label.text.slice(at + len)];
            const linked = escaped(head) + "<a href=\"part\">" + escaped(part) + "</a>" + escaped(tail);
            const twin = createTemporaryObject(twinC, root, { text: linked, font: label.font, width: label.width, wrapMode: label.wrapMode });
            compare(twin.lineCount, label.lineCount, "the twin breaks its lines as the drawn text does");
            const lineH = twin.contentHeight / twin.lineCount;
            for (let line = 0; line < twin.lineCount; line++) {
                const xs = [];
                for (let x = 0; x < twin.width; x++)
                    if (twin.linkAt(x, (line + 0.5) * lineH) === "part")
                        xs.push(x);
                if (xs.length > 0)
                    return { line: line, x: (xs[0] + xs[xs.length - 1]) / 2 };
            }
            fail(JSON.stringify(part) + " is laid out");
        }
        // Whether place `a` reads before place `b`: an earlier line, else further left, or right in a right-to-left UI.
        function before(a, b, rtl) {
            if (a.line !== b.line)
                return a.line < b.line;
            return rtl ? a.x > b.x : a.x < b.x;
        }
        // Data rows: in each theme and UI language, one per entry `each(theme, tag)` gives.
        function rows(each) {
            const out = [];
            for (const t of [N, E, D])
                for (const tag of Object.keys(root.uis))
                    each(t, tag).forEach(r => out.push(Object.assign({}, r, { lk: t.lk, ui: root.uis[tag], tag: t.lk.look.id + " " + tag + " " + r.tag })));
            return out;
        }

        // Space bar `w` wide in face state `st`, theme `lk` and UI language `ui`.
        function spaceBar(w, st, lk, ui) {
            const kv = Object.assign({}, root.cell, { x: 0, y: 0, w: w, h: root.cell.h * root.s });
            return createTemporaryObject(spaceC, root, { kv: kv, ks: st.keys[root.cell.id], lk: lk, lang: st.lang, res: Board.resOf(lk, ui) });
        }
        // The pieces space bar `key` draws, in reading order, laid out now rather than at the row's next polish.
        function piecesOf(key) {
            const pieces = Board.all(key, o => o.font !== undefined && o.text !== undefined && o.text !== "");
            pieces[0].parent.forceLayout();
            return pieces;
        }
        // The space bar text of `key`, which holds the pieces and the room they share.
        function barOf(key) {
            return Board.all(key, o => o.view !== undefined && o.host !== undefined)[0];
        }
        // Where piece `p` starts and ends across `key`.
        function span(key, p) {
            const x = p.mapToItem(key, 0, 0).x;
            return [x, x + p.width];
        }

        function test_the_space_bar_reads_the_language_first_data() {
            return rows((t, tag) => Order.texts[tag].spaces.map(e => ({ tag: e.state, entry: e })));
        }
        // The bar draws the hub's pieces in a row that reads the UI's way, centred together on the bar, whichever way the
        // layout's own names read (edge case 14): the language reads first, and nothing else moves.
        function test_the_space_bar_reads_the_language_first(row) {
            const e = row.entry;
            const key = spaceBar(root.cell.w * root.s, Face.states[e.state], row.lk, row.ui);
            const pieces = piecesOf(key);
            compare(pieces.map(p => [p.text, p.ar]), e.view.pieces.map(p => [p.text, p.ar]), "the bar draws the hub's pieces");
            compare(pieces.map(p => p.text).join(""), e.text, "they read as the text readers hear");
            const [lang, layout] = [span(key, pieces[0])[0], span(key, pieces[pieces.length - 1])[0]];
            verify(row.ui.lang.rtl ? lang > layout : lang < layout, "the language reads first");
            const bar = barOf(key);
            const [from, to] = [Math.min(...pieces.map(p => span(key, p)[0])), Math.max(...pieces.map(p => span(key, p)[1]))];
            fuzzyCompare((from + to) / 2, bar.mapToItem(key, bar.width / 2, 0).x, 1, "the pieces are centred together");
        }

        function test_a_narrow_space_bar_elides_the_language_inside_its_pads_data() {
            return rows((t, tag) => t === N ? Order.texts[tag].spaces.map(e => ({ tag: e.state, entry: e })) : []);
        }
        // On a bar whose room is half the language name, the name elides inside the pads and the pieces after it draw
        // nothing, as the one text elided before (no joiner left dangling), whichever way the UI reads.
        function test_a_narrow_space_bar_elides_the_language_inside_its_pads(row) {
            const st = Face.states[row.entry.state];
            const w = root.cell.w * root.s;
            const wide = spaceBar(w, st, row.lk, row.ui);
            const room = piecesOf(wide)[0].implicitWidth / 2;
            const key = spaceBar(w - barOf(wide).room + room, st, row.lk, row.ui);
            const [pieces, bar] = [piecesOf(key), barOf(key)];
            fuzzyCompare(bar.room, room, 1, "the bar's room is half the language name");
            fuzzyCompare(pieces[0].width, bar.room, 1, "the language fills the room and elides");
            for (const p of pieces.slice(1))
                verify(!p.visible || p.width === 0 && p.contentWidth === 0, "nothing after it draws: " + JSON.stringify(p.text));
            const [lo, hi] = [bar.mapToItem(key, (bar.width - bar.room) / 2, 0).x, bar.mapToItem(key, (bar.width + bar.room) / 2, 0).x];
            for (const p of pieces.filter(q => q.visible)) {
                const [from, to] = span(key, p);
                verify(from >= lo - 1 && to <= hi + 1, JSON.stringify(p.text) + " stays inside the pads");
            }
        }

        function test_a_reset_notice_names_its_settings_in_order_before_the_count_data() {
            const reset = tag => Order.texts[tag].reset;
            return rows((t, tag) => [{ tag: "one line", entry: reset(tag), wrap: false }, { tag: "wrapped", entry: reset(tag), wrap: true }]);
        }
        function test_a_reset_notice_names_its_settings_in_order_before_the_count(row) {
            const e = row.entry;
            const label = createTemporaryObject(noteC, root, { lk: row.lk, res: Board.resOf(row.lk, row.ui), wrap: row.wrap, text: e.text });
            const [first, second] = e.names.map(n => placeOf(label, n));
            const count = placeOf(label, e.more);
            verify(before(first, second, row.ui.lang.rtl), "the settings read in their order");
            verify(before(second, count, row.ui.lang.rtl), "the settings read before the count");
        }

        function test_a_shortcuts_tip_reads_its_keys_left_to_right_after_its_name_data() {
            return rows((t, tag) => Order.texts[tag].tips.map(e => ({ tag: e.keys, entry: e })));
        }
        // Each key and mark reads left to right, as keyboards print them, and the name reads first in its UI: Arabic
        // starts on the keys, so the line runs left to right with the name on their right.
        function test_a_shortcuts_tip_reads_its_keys_left_to_right_after_its_name(row) {
            const e = row.entry;
            const label = createTemporaryObject(tipC, root, { lk: row.lk, res: Board.resOf(row.lk, row.ui), text: e.text });
            const from = e.text.indexOf(e.keys);
            verify(from >= 0, "the tip holds its keys");
            const marks = [...e.keys].map((c, i) => ({ c: c, at: from + i })).filter(m => m.c.trim().length > 0);
            const keys = marks.map(m => placeAt(label, m.at, 1));
            for (let i = 1; i < keys.length; i++)
                verify(before(keys[i - 1], keys[i], false), marks[i - 1].c + " reads before " + marks[i].c);
            const rtl = row.ui.lang.rtl;
            const edge = rtl ? keys[keys.length - 1] : keys[0];
            verify(before(placeOf(label, e.name), edge, rtl), "the name reads first");
        }

        function test_an_arabic_cloud_lines_latin_runs_read_left_to_right_data() {
            const each = e => [{ tag: e.tag + " one line", entry: e, wrap: false }, { tag: e.tag + " wrapped", entry: e, wrap: true }];
            return rows((t, tag) => Order.texts[tag].runs.reduce((all, e) => all.concat(each(e)), []));
        }
        // A web address, a service's own words or a number keeps its characters left to right inside an Arabic line or a
        // card's part, so no mark at its end, such as the slashes of https://, shows on its other side.
        function test_an_arabic_cloud_lines_latin_runs_read_left_to_right(row) {
            const e = row.entry;
            const label = createTemporaryObject(noteC, root, { lk: row.lk, res: Board.resOf(row.lk, row.ui), wrap: row.wrap, text: e.text });
            for (const run of e.runs) {
                const from = e.text.indexOf(run);
                verify(from >= 0, run + " is drawn");
                const marks = [...run].map((c, i) => ({ c: c, at: from + i })).filter(m => m.c.trim().length > 0);
                const places = marks.map(m => placeAt(label, m.at, 1));
                for (let i = 1; i < places.length; i++)
                    verify(before(places[i - 1], places[i], false), run + ": " + marks[i - 1].c + " reads before " + marks[i].c);
            }
        }
    }
}
