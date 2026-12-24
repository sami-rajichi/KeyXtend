// What the book's pictures show of Dictation (P14): the bar while it listens, without a model and after a dictation, and the
// pages of the Voice panel, all made up. The picture tool takes the places from the fixture `shownvoice.js` that this holds
// to them.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "pointer.js" as Pointer
import "setkit.js" as Kit
import "fixtures/bookvoice.js" as Book
import "fixtures/shownvoice.js" as Shown
import "../../kx-theme/fixtures/look-native-light.js" as Day
import "../../kx-theme/fixtures/look-et66-dark.js" as Evening

Item {
    id: root
    width: 200
    height: 100

    // The bar's pages, and how many rows a page of the panel has where it is not the settings' own number.
    readonly property var bars: ["listens", "no-model", "typed"]
    readonly property int usual: 5
    readonly property var rows: ({ ask: 4, models: 4, file: 4, compare: 4, device: 3, history: 2, service: 2, cloud: 1, card: 1, key: 1 })
    // How high the box of a text's own words is, as the buttons beside them.
    readonly property real high: 32

    Component { id: uiC; FakeUi {} }
    Component { id: voiceC; FakeVoice {} }
    Component { id: barC; VoiceBar {} }
    Component { id: boxC; VoiceBox {} }

    ShownCase {
        name: "shown_voice"
        host: root
        looks: [Day.lk, Evening.lk]
        held: Shown.views
        named: ["voice.row-"]
        views: {
            const all = {};
            for (const name of Object.keys(Book.views.en))
                all["voice-" + name] = root.bars.includes(name) ? { on: "voice-bar", draw: (lk, tag) => bar(lk, tag, name) } : { on: "voice", draw: (lk, tag) => panel(lk, tag, name) };
            return all;
        }

        // The window `box` at rest: the item that holds its parts and their boxes' corner, and its size.
        function laid(box) {
            tryVerify(() => box.contentItem.width === box.width, 2000, "it has its size");
            verify(waitForPolish(box), "laid out");
            const body = box.body;
            tryVerify(() => body.scale === 1 && body.opacity === 1 && body.y === 0, 2000, "it rests");
            return [box.contentItem, box.contentItem, [box.width, box.height]];
        }
        function bar(lk, tag, name) {
            const voice = createTemporaryObject(voiceC, root, { page: null });
            const box = createTemporaryObject(barC, root, {
                voice: voice, lk: lk, res: Board.resOf(lk, uis[tag]), s: 1, ar: uis[tag].lang.rtl,
                box: () => "null", logical: (x, y) => ({ x: x, y: y }), now: () => 0
            });
            Pointer.through([box]);
            voice.page = Kit.copy(Book.views[tag][name]);
            tryVerify(() => box.visible, 2000, "it shows");
            return laid(box);
        }
        function panel(lk, tag, name) {
            const ui = uis[tag];
            const v = Kit.copy(Book.views[tag][name]);
            const bare = createTemporaryObject(barC, root, {
                voice: createTemporaryObject(voiceC, root, { page: null }), lk: lk, res: Board.resOf(lk, ui), s: 1, ar: ui.lang.rtl,
                box: () => "null", logical: (x, y) => ({ x: x, y: y }), now: () => 0
            });
            const box = createTemporaryObject(boxC, root, {
                ui: createTemporaryObject(uiC, root, { texts: ui.texts, lang: ui.lang, look: lk }),
                voice: createTemporaryObject(voiceC, root), lk: lk, res: Board.resOf(lk, ui), s: 1,
                view: v.panel, round: v.round, rows: root.rows[name] || root.usual, ar: ui.lang.rtl
            });
            Pointer.through([box]);
            box.open();
            return laid(box).concat([[bare.room.w, bare.room.h]]);
        }
        // The bar's dot, its wave and the words it typed, and the panel's line about the models folder: from its sign to the
        // end of its path, but the words alone where the sign stands far from them.
        function unnamed(all, from) {
            const found = {};
            const only = (name, is) => all.filter(is).slice(0, 1).forEach(o => found[name] = o);
            only("drawn-dot", o => o.pulsing !== undefined);
            only("drawn-wave", o => o.rippling !== undefined);
            const wordy = all.filter(o => o.contentWidth !== undefined && !!o.text);
            const own = o => box(from, o, ...letters(o));
            const said = wordy.filter(o => Object.values(Book.views).some(v => v.typed.bar.text.text === o.text));
            const holds = o => o.Accessible.id === "" && o.Accessible.role !== Accessible.ListItem;
            if (said.length === 1 && found["drawn-dot"] === undefined && holds(said[0]) && all.every(o => o.Accessible.role !== Accessible.ListItem)) {
                const [x, y, w, h] = own(said[0]);
                found["drawn-words"] = [x, y + (h - root.high) / 2, w, root.high].map(v => Math.round(v * 10) / 10);
            }
            const path = wordy.filter(o => o.text.includes("KeyXtend"));
            if (path.length === 1) {
                const line = path[0].parent;
                const signs = all.filter(o => o.icon !== undefined && o.parent === line.parent && o.width > 0);
                const [x, y, w, h] = own(path[0]);
                const sign = signs.length === 1 ? box(from, signs[0]) : null;
                const near = sign && x - sign[0] - sign[2] <= root.high;
                const left = near ? sign[0] : x;
                found["drawn-folder"] = [left, y, x + w - left, h].map(v => Math.round(v * 10) / 10);
            }
            return found;
        }
    }
}
