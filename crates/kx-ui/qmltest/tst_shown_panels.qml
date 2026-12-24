// What the book's pictures show in a window that comes up by itself (P14): the panels of Clipboard history and Quick-fill
// with the picture tool's made-up lists, the strip of small keys, and the question before the first translation. The
// tool takes the places from the fixture `shownpanels.js` that this holds to them.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "clipkit.js" as Clips
import "pointer.js" as Pointer
import "setkit.js" as Kit
import "fixtures/bookviews.js" as Book
import "fixtures/face.js" as Face
import "fixtures/sel.js" as Sel
import "fixtures/settingstranslate.js" as Translate
import "fixtures/shownpanels.js" as Shown
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as Day
import "../../kx-theme/fixtures/look-et66-dark.js" as Evening

Item {
    id: root
    width: 200
    height: 100

    // One key row at size 1, and how wide the keyboard is drawn, which the banner may be too.
    readonly property real row: Face.board.keys.find(k => !k.side && k.kind === "char").h
    readonly property real wide: Face.board.plate.w

    Component { id: uiC; FakeUi {} }
    Component { id: fillC; FakeFill {} }
    Component { id: clipBoxC; ClipBox {} }
    Component { id: fillBoxC; QuickFillBox {} }
    Component { id: stripC; SelChips {} }
    Component { id: noteC; Notice {} }

    ShownCase {
        name: "shown_panels"
        host: root
        looks: [Day.lk, Evening.lk]
        held: Shown.views
        named: ["clip.row-", "fill.row-", "sel."]
        views: {
            const all = {
                "strip-four": { on: "strip", draw: (lk, tag) => strip(lk, tag, Sel.views[tag].both) },
                "strip-paste": { on: "strip", draw: (lk, tag) => strip(lk, tag, pasting(tag)) },
                "strip-done": { on: "strip", draw: (lk, tag) => strip(lk, tag, Sel.views[tag].ticked) },
                "ask-translate": { on: "notice", draw: ask, each: true }
            };
            for (const name of Object.keys(Book.views.en))
                all[name] = name.startsWith("fill") ? { on: "fill", draw: (lk, tag) => fills(lk, tag, name) } : { on: "clip", draw: (lk, tag) => clips(lk, tag, name) };
            return all;
        }

        // The window `box`, laid out and at rest after it popped in: the item that holds its parts and their boxes'
        // corner, and its size.
        function laid(box) {
            verify(waitForPolish(box), "laid out");
            const body = box.body;
            tryVerify(() => body.scale === 1 && body.opacity === 1 && body.y === 0, 2000, "it rests");
            return [box.contentItem, box.contentItem, [box.width, box.height]];
        }
        // What a panel over a stand-in Ui needs in look `lk` and language `tag`, showing `v`.
        function props(lk, tag, v) {
            const ui = uis[tag];
            return { ui: createTemporaryObject(uiC, root), lk: lk, res: Board.resOf(lk, ui), s: 1, view: v, rows: En.settings.pageRows, rtl: ui.lang.rtl };
        }
        function clips(lk, tag, name) {
            const v = Kit.copy(Book.views[tag][name]);
            v.rows.forEach(r => r.thumb = r.thumb ? Clips.picture : null);
            const box = createTemporaryObject(clipBoxC, root, props(lk, tag, v));
            Pointer.through([box]);
            box.open();
            return laid(box);
        }
        function fills(lk, tag, name) {
            const own = { fill: createTemporaryObject(fillC, root) };
            const box = createTemporaryObject(fillBoxC, root, Object.assign(own, props(lk, tag, Kit.copy(Book.views[tag][name]))));
            Pointer.through([box]);
            box.open();
            return laid(box);
        }
        // The strip after a click into a box: Paste alone.
        function pasting(tag) {
            const v = Kit.copy(Sel.views[tag].both);
            v.chips = v.chips.filter(c => c.id === "paste");
            return v;
        }
        function strip(lk, tag, v) {
            const ui = createTemporaryObject(uiC, root, { selView: v });
            const box = createTemporaryObject(stripC, root, {
                ui: ui, lk: lk, res: Board.resOf(lk, uis[tag]), s: 1, row: root.row, ar: uis[tag].lang.rtl,
                clear: () => [], logical: (x, y) => ({ x: x, y: y }), lift: t => {}, tips: false
            });
            tryVerify(() => box.visible, 2000, "it shows");
            return laid(box);
        }
        // The banner's answers have no ids: the one that turns the question down goes by its name, the rest are one box.
        property string later
        function ask(lk, tag) {
            const asked = Translate.asks[tag];
            later = asked.ask.no;
            const ui = createTemporaryObject(uiC, root, { notices: [asked] });
            const note = createTemporaryObject(noteC, root, {
                ui: ui, lk: lk, res: Board.resOf(lk, uis[tag]), s: 1, widest: root.wide, spot: (w, h) => Qt.point(0, 0)
            });
            tryVerify(() => note.visible, 2000, "it shows");
            return laid(note);
        }
        function unnamed(all) {
            const answers = all.filter(o => o.Accessible.role === Accessible.Button && o.Accessible.id === "" && o.width > 0);
            const down = answers.filter(o => o.Accessible.name === later);
            return down.length === 1 ? { later: down[0], answers: answers.filter(o => o !== down[0]) } : {};
        }
    }
}
