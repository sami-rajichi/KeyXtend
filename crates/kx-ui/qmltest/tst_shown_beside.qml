// What the book's pictures show beside the keyboard (P14): the banner with three of the app's own notices, the menu of the
// tray's icon, the bubble of a minimised keyboard and the label of a grey key. The picture tool takes the places from the
// fixture `shownbeside.js` that this holds to them.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "pointer.js" as Pointer
import "fixtures/booknotes.js" as Notes
import "fixtures/shownbeside.js" as Shown
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as Day
import "../../kx-theme/fixtures/look-et66-dark.js" as Evening

Item {
    id: root
    width: 200
    height: 100

    // How wide the narrow keyboard of the pictures is, without its side block, which the banner may be too, and its size.
    readonly property real narrow: 552.78
    readonly property real size: 0.8

    Component { id: uiC; FakeUi {} }
    Component { id: noteC; Notice {} }
    Component { id: menuC; TrayMenu {} }
    Component { id: bubbleC; Bubble {} }
    Component { id: tipC; Tip {} }
    Component { id: windowC; Window { width: 400; height: 200 } }

    ShownCase {
        name: "shown_beside"
        host: root
        looks: [Day.lk, Evening.lk]
        held: Shown.views
        named: []
        views: ({
            "note-news": { on: "notice", draw: (lk, tag) => note(lk, tag, "news") },
            "note-simple": { on: "notice", draw: (lk, tag) => note(lk, tag, "simple") },
            "note-stopped": { on: "notice", draw: (lk, tag) => note(lk, tag, "stopped") },
            "menu": { on: "menu", draw: menu },
            "bubble": { on: "bubble", draw: bubble },
            "tip-mouse": { on: "tip", draw: (lk, tag) => tip(lk, tag, "key.rclick", "tip.mouse-off") }
        })

        // The answer that closes the banner's notice, by its name.
        property string later

        // The window `box` at rest: the item that holds its parts and their boxes' corner, and its size.
        function laid(box) {
            tryVerify(() => box.contentItem.width === box.width, 2000, "it has its size");
            verify(waitForPolish(box), "laid out");
            const body = box.body || null;
            if (body)
                tryVerify(() => body.scale === 1 && body.opacity === 1 && body.y === 0, 2000, "it rests");
            return [box.contentItem, box.contentItem, [box.width, box.height]];
        }
        // The banner with the notice `name`, over a keyboard without its side block: its boxes count at size 1.
        function note(lk, tag, name) {
            const told = Notes.notes[tag][name];
            const ui = createTemporaryObject(uiC, root, { notices: [told] });
            const box = createTemporaryObject(noteC, root, {
                ui: ui, lk: lk, res: Board.resOf(lk, uis[tag]), s: 1, widest: root.narrow, spot: (w, h) => Qt.point(0, 0)
            });
            later = told.ask ? told.ask.no : uis[tag].texts["button.ok"];
            tryVerify(() => box.visible, 2000, "it shows");
            return laid(box);
        }
        function menu(lk, tag) {
            const res = Board.resOf(lk, uis[tag]);
            res.fam.tray = res.fam.ui;
            res.tray = res.tr;
            const box = createTemporaryObject(menuC, root, { lk: lk, res: res, spot: () => Qt.point(0, 0), graceMs: En.settings.trayGraceMs });
            Pointer.through([box]);
            box.toggle(0, 0);
            return laid(box);
        }
        function bubble(lk, tag) {
            const box = createTemporaryObject(bubbleC, root, { lk: lk, res: Board.resOf(lk, uis[tag]), tipMs: 0, tips: false, lift: () => {} });
            Pointer.through([box]);
            box.visible = true;
            return laid(box);
        }
        // The label of the key named `name` with the reason `note` why it is grey, over a button.
        function tip(lk, tag, name, note) {
            const res = Board.resOf(lk, uis[tag]);
            const over = createTemporaryObject(windowC, root);
            const box = createTemporaryObject(tipC, root, { transientParent: over, lk: lk, res: res, ms: 0, shows: true, lift: () => {} });
            over.visible = true;
            box.hint(res.noteTip(res.tr(name), res.tr(note)), over.contentItem);
            tryVerify(() => box.visible, 2000, "it shows");
            return laid(box);
        }
        // The banner's answers, the menu's rows from above, and the label's words, which no reader finds.
        function unnamed(all, from) {
            const has = role => all.filter(o => o.Accessible.role === role && o.Accessible.id === "" && o.width > 0);
            const found = {};
            has(Accessible.MenuItem).forEach((o, n) => found["item-" + n] = o);
            const answers = has(Accessible.Button);
            const down = answers.filter(o => o.Accessible.name === later);
            if (down.length === 1) {
                found.later = down[0];
                found.answers = answers.filter(o => o !== down[0]);
            }
            const words = all.filter(o => o.contentWidth !== undefined && !!o.text);
            if (Object.keys(found).length === 0 && words.length === 1)
                found["drawn-tip"] = words[0];
            return found;
        }
    }
}
