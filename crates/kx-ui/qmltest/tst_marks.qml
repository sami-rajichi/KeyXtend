// Arabic marks on their dotted circle as a key's main legend draws them, in each theme's mark font: the blank cap
// between a mark's ink and the circle's, which the font's own anchors set. No token moves a mark on its circle, so the
// test reports each theme's gaps for the owner's hands-on check (P13).
pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import "../qml"
import "fixtures/face.js" as Face
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D
import "board.js" as Board
import "fonts.js" as Fonts

Item {
    id: root
    width: Face.board.plate.w
    height: Face.board.plate.h

    // The bundled fonts, from where the texts test lays them out.
    property var bundled: []
    // Each theme's gaps, one line each, logged once every theme ran.
    property var report: ({})

    Component { id: keyC; Key {} }

    TestCase {
        id: test
        name: "marks"
        when: windowShown

        // The Shift state, whose main legends are single marks on their circle, above it and below it.
        readonly property var state: Face.states["ar-shift"]

        // The bundled fonts load once, for every row.
        function initTestCase() {
            root.bundled = Board.loadFonts(root);
        }
        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // The gaps of every theme, side by side, for the owner to judge in the hands-on check.
        function cleanupTestCase() {
            for (const id in root.report)
                console.log("marks over their circle, " + id + ": " + root.report[id]);
        }

        // The top and bottom rows of `px`.
        function rows(px) {
            const ys = px.map(p => p[1]);
            return [Math.min(...ys), Math.max(...ys)];
        }
        // The window grabbed in device pixels.
        function shot() {
            return Board.grab(test, root, root.Window.window.devicePixelRatio);
        }

        // Key `id` in look `lk` at size 1: its mark's code, whether it sits above the circle, and the blank cap between
        // their inks in px, less the one pixel that centres of touching inks are apart (as tst_corners).
        function gap(lk, id) {
            const kv = Face.board.keys.find(k => k.id === id);
            const ks = state.keys[id];
            const props = { kv: kv, ks: ks, lk: lk, lang: state.lang, design: Face.board.lang_key, s: 1 };
            const key = createTemporaryObject(keyC, root, Object.assign(props, { res: Board.resOf(lk, Ar) }));
            tryVerify(() => Board.all(key, o => o.isChar === true).every(o => !o.clip), 2000, "the legends rose in");
            const l = Board.all(key, o => o.font !== undefined && o.visible && o.text === ks.main)[0];
            verify(l, id + ": its marks are drawn");
            const marked = shot();
            // The circle alone: the legend's first character, the base the face draws before a mark.
            l.text = String.fromCodePoint(ks.main.codePointAt(0));
            const plain = shot();
            l.opacity = 0;
            const bare = shot();
            const k = bare.width / root.width;
            const b = Board.inkBox(key, l, k);
            const [m, c] = [rows(Board.ink(marked, plain, b)), rows(Board.ink(plain, bare, b))];
            const above = m[1] < (c[0] + c[1]) / 2;
            const blank = (above ? c[0] - m[1] : m[0] - c[1]) - 1;
            key.visible = false;
            key.destroy();
            return { mark: ks.main.codePointAt(1).toString(16), above: above, px: blank / k };
        }

        // Every theme draws each mark clear of its circle, above it or below it, and reports how far, in px at size 1.
        function test_each_mark_sits_clear_of_its_circle_data() {
            return [N, E, D].map(t => ({ tag: t.lk.look.id, lk: t.lk }));
        }
        function test_each_mark_sits_clear_of_its_circle(row) {
            Fonts.need([row.lk.look.mark_fonts[0]], skip);
            tryVerify(() => Board.loaded(root.bundled), 5000, "the bundle is laid out by the texts test");
            const ids = Object.keys(state.keys).filter(id => state.keys[id].main_mark);
            const gaps = ids.map(id => gap(row.lk, id));
            verify(gaps.some(g => g.above) && gaps.some(g => !g.above), "marks above and below, the case this test is for");
            const at = g => g.mark + (g.above ? " above " : " below ") + g.px.toFixed(2);
            root.report[row.tag] = gaps.map(at).join(", ");
            compare(gaps.filter(g => g.px < 0).map(at), [], "a mark runs into its circle");
        }
    }
}
