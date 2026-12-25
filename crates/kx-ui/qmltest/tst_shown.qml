// What the book's pictures show where words decide how things lie (P14): each view is drawn here as the product draws it,
// and the picture tool takes its places from the fixture `shown.js` that this holds to it. A view that is new or lies
// otherwise is printed after "SHOWN" as the fixture's own line, on the PC that takes the pictures.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "fixtures/book.js" as Book
import "fixtures/face.js" as Face
import "fixtures/settingslists.js" as Lists
import "fixtures/settingsparts.js" as Parts
import "fixtures/shown.js" as Shown
import "fixtures/words.js" as Words
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as Day
import "../../kx-theme/fixtures/look-et66-dark.js" as Evening
import "../../kx-theme/fixtures/look-dolch-light.js" as Dolch

Item {
    id: root
    width: 760
    height: 120

    Component { id: barC; TopBar {} }

    ShownCase {
        name: "shown"
        host: root
        looks: [Day.lk, Evening.lk]
        held: Shown.views
        named: ["words.chip-"]

        // What the fixture calls what has no id: a tile, before its number, the box around a row's buttons, before the
        // row's id, and the buttons of Settings' foot. Then the rows whose buttons a picture marks, and the tiles that are
        // ticked, in their order.
        readonly property string tile: "tile-"
        readonly property string buttons: "buttons-"
        readonly property var feet: ["foot-left", "foot-right"]
        readonly property var pressed: ["settings.row.clipboard.keep_days"]
        readonly property var ticks: ["copy-all", "save", "find"]
        // The version's words on the page About with the room after them that its mark takes, for a number beside them.
        readonly property string version: "drawn-version"
        readonly property real beside: 15
        // The least size of a keyboard, `[keyboard] size_min`.
        readonly property real least: 0.8

        views: ({
            "words-five": { on: "keyboard", draw: (lk, tag) => row(lk, tag, chips(tag, "begun", "word", Infinity)) },
            "words-finish": { on: "keyboard", draw: (lk, tag) => row(lk, tag, chips(tag, "begun", "word", Book.few)) },
            "words-next": { on: "keyboard", draw: (lk, tag) => row(lk, tag, chips(tag, "after", "word", Book.few)) },
            "words-endings": { on: "keyboard", draw: (lk, tag) => row(lk, tag, chips(tag, "address", "domain", Book.few)) },
            "words-known": { on: "keyboard", draw: (lk, tag) => row(lk, tag, lane(tag, Book.known, "email")) },
            "words-forget": { on: "keyboard", draw: (lk, tag) => row(lk, tag, chips(tag, "begun", "word", Book.few, true)) },
            "words-menu": { on: "keyboard", draw: menu },
            "words-lock": { on: "keyboard", draw: (lk, tag) => row(lk, tag, Words.lanes.locked) },
            "arrange": { on: "settings", draw: (lk, tag) => arrange(lk, tag, []) },
            "arranged": { on: "settings", draw: (lk, tag) => arrange(lk, tag, ticks) },
            "days": { on: "settings", draw: (lk, tag) => list(lk, tag, "days", "keep_days") },
            "strip-keys": { on: "settings", draw: (lk, tag) => list(lk, tag, "strip-keys", "keys") },
            "endings": { on: "settings", draw: (lk, tag) => page(lk, tag, Lists.views[tag].endings, Book.widths.row) },
            "line": { on: "settings", draw: (lk, tag) => page(lk, tag, Lists.views[tag].typed, Book.widths.row) },
            "typed": { on: "settings", draw: typed },
            "about": { on: "settings", draw: (lk, tag) => page(lk, tag, Kit.about(tag, 0), Book.widths.row) }
        })

        // The lane that offers `texts` in language `tag`, each a chip of `kind`, or to forget them.
        function lane(tag, texts, kind, forgetting) {
            const says = uis[tag].texts[forgetting ? "chip.forget-name" : "chip.name"];
            const chip = t => ({ arabic: Board.arabic(t), kind: kind, name: says.replace("{$word}", t), text: t });
            return Object.assign({}, Words.lanes.chips, { chips: texts.map(chip), forgetting: !!forgetting });
        }
        // The one of at most `most` of the book's words `of`.
        function chips(tag, of, kind, most, forgetting) {
            return lane(tag, Book.chips[tag][of].slice(0, most), kind, forgetting);
        }
        // The lane of the top bar that shows `lane` on a keyboard of size `size`, the first one unless given.
        function row(lk, tag, lane, size) {
            const [ui, s, at] = [uis[tag], size || 1, Face.board.bar];
            const box = { x: at.x * s, y: at.y * s, w: at.w * s, h: at.h * s };
            const props = { box: box, lk: lk, res: Board.resOf(lk, ui), s: s, preset: 1, presets: Face.board.presets.length, sizes: ui.lang.sizes, dark: lk.dark, lane: lane, rtl: ui.lang.rtl };
            const bar = createTemporaryObject(barC, root, props);
            verify(waitForPolish(bar.Window.window), "laid out");
            return [Kit.all(bar, o => o.fits !== undefined && o.forgetting !== undefined)[0], root];
        }
        function menu(lk, tag) {
            const [lane, from] = row(lk, tag, Words.lanes.chips);
            lane.open = true;
            const shelf = Kit.all(lane, o => o.visible && o.Accessible.id === "words.menu-forget")[0].parent.parent;
            tryVerify(() => shelf.scale === 1 && shelf.y === 0 && shelf.opacity === 1, 2000, "it rests");
            return [lane, from];
        }
        // Settings on the page `v`, `w` units wide.
        function page(lk, tag, v, w) {
            const [win, settings] = opened(tag, lk);
            settings.capped = true;
            settings.spotJson = JSON.stringify({ x: 0, y: 0, w: w });
            win.place();
            win.read();
            show(win, v);
            return [win.contentItem, win.contentItem];
        }
        // The view `name`: the first page of the list with the row `key` in the narrowest window, as the hub pages it
        // by what its words need. Where the letters are of another width, it has the rows of the fixture's page.
        function list(lk, tag, name, key) {
            const [at] = page(lk, tag, Kit.showing(tag, key, false), Book.widths.panel);
            const win = at.Window.window;
            const all = Kit.lists(tag).find(v => !v.advanced && v.rows.some(r => r.key === key));
            const pages = Kit.split(win, all, win.page.rows);
            const view = held[called(name, lk, tag)];
            const drawn = r => !!view.parts[[names.ids.row, r.owner, r.key].join(".")];
            if (!placed && view)
                pages[0].rows = [].concat(...pages.map(p => p.rows)).filter(drawn);
            show(win, pages[0]);
            return [at, at];
        }
        // The first page of the shortcuts' order, as a new user has it, after a click on each of `ticked`.
        function arrange(lk, tag, ticked) {
            const v = Kit.copy(Parts.views[tag][ticked.length ? "ticked" : "arrange"]);
            const a = v.arrange;
            a.save.name = a.save.name.replace(/\d+/, ticked.length);
            a.tiles = Book.shortcuts.slice(0, a.tiles.length).map(id => {
                const name = uis[tag].texts["shortcut." + id];
                const number = ticked.indexOf(id) + 1 || null;
                return { icon: "shortcuts." + id, id: id, label: number ? [name, number].join(" ") : name, name: name, number: number };
            });
            return page(lk, tag, v, Book.widths.tiles);
        }

        // The typed line of the page Email endings with the book's ending in it, which looks right.
        function typed(lk, tag) {
            const v = Kit.copy(Lists.views[tag].ok);
            v.endings.typed.text = Book.ending[tag];
            return page(lk, tag, v, Book.widths.row);
        }

        // The version's words of the page About among `all`, and the room after them, from the item `from`; none elsewhere.
        function versionOf(all, from) {
            const card = all.find(o => o.view && !!o.view.said);
            if (!card)
                return {};
            const said = Kit.texts(card, card.view.said)[0];
            const [x, y, w, h] = box(from, said, ...letters(said));
            return { [version]: [card.ar ? x - beside : x, y, w + beside, h].map(v => Math.round(v * 10) / 10) };
        }
        // The tiles to tick, line by line and each from the left, the buttons of a row and those of Settings' foot, and the
        // version on the page About.
        function unnamed(all, from) {
            const found = versionOf(all, from);
            const line = o => { const at = o.mapToItem(root, 0, 0); return [Math.round(at.y), at.x]; };
            const ticked = all.filter(o => o.Accessible.role === Accessible.CheckBox);
            ticked.sort((a, b) => line(a)[0] - line(b)[0] || line(a)[1] - line(b)[1]);
            ticked.forEach((o, n) => found[tile + n] = o);
            for (const row of all.filter(o => pressed.includes(o.Accessible.id)))
                found[buttons + row.Accessible.id] = Kit.all(row, o => heard(o, Accessible.Button));
            const beside = feetOf(all);
            feet.forEach((name, n) => {
                if (beside[n])
                    found[name] = beside[n];
            });
            return found;
        }
        // The buttons of `all` next to the pager of Settings, at its left and its right; where one page is all, the first
        // and the last of the foot.
        function feetOf(all) {
            const part = (of, n) => all.find(o => o.Accessible.id === [of, n].join("."));
            const [left, middle] = [o => o.mapToItem(root, 0, 0).x, o => Math.round(o.mapToItem(root, 0, o.height / 2).y)];
            const of = all.filter(o => o.Accessible.role === Accessible.Button && o.width > 0).sort((a, b) => left(a) - left(b));
            const pager = ["previous", "next"].map(n => part(names.ids.foot, n));
            if (pager[0] && pager[1]) {
                const on = of.filter(o => middle(o) === middle(pager[0]));
                return [on.filter(o => left(o) < left(pager[0])).pop(), on.find(o => left(o) > left(pager[1]))];
            }
            const list = part(names.ids.rail, "look");
            if (!list)
                return [];
            const page = of.filter(o => left(o) > left(list) + list.width);
            const low = Math.max(...page.map(middle));
            const on = page.filter(o => middle(o) === low);
            return [on[0], on[on.length - 1]];
        }
        // The password box's note stands whole beside the Quick-fill button, down to the least size.
        function test_the_lock_says_its_whole_sentence_data() {
            const all = [];
            for (const lk of looks.concat([Dolch.lk]))
                for (const lang of Kit.langs)
                    for (const size of [least].concat(Face.board.presets))
                        all.push({ tag: [lk.look.id, lang, size].join("-"), lk: lk, lang: lang, size: size });
            return all;
        }
        function test_the_lock_says_its_whole_sentence(data) {
            const [lane] = row(data.lk, data.lang, Words.lanes.locked, data.size);
            const note = Kit.texts(lane, uis[data.lang].texts["chip.locked"]).find(t => t.visible);
            verify(!!note && !note.truncated, "whole, " + (note && [note.implicitWidth, note.width]));
            const fill = Kit.all(lane, o => o.visible && o.Accessible.id === "words.fill")[0];
            const [at, end] = [fill.mapToItem(lane, 0, 0).x, note.mapToItem(lane, note.width, 0).x];
            verify(end < at && at + fill.width <= lane.width, "beside Quick-fill, " + [end, at, fill.width, lane.width]);
        }
    }
}
