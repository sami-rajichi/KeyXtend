// What the book's pictures show of Snip (P14): the bar at the start, the frame with its small keys, the question, the keys
// around a video, the window in which one draws, and the panel, all over made-up ground. The picture tool takes the places
// from the fixture `shownsnip.js` that this holds to them; there a window's own place counts from the corner of the ground.
import QtQuick
import QtTest
import "../qml"
import "pointer.js" as Pointer
import "setkit.js" as Kit
import "snipkit.js" as Snips
import "fixtures/booksnip.js" as Book
import "fixtures/shownsnip.js" as Shown
import "../../kx-theme/fixtures/look-native-light.js" as Day
import "../../kx-theme/fixtures/look-et66-dark.js" as Evening

Item {
    id: root
    width: 200
    height: 100

    // The pages by the window that holds their parts; every other one is drawn in.
    readonly property var hosts: ({
            pick: "snip-bar", frame: "snip-strip", strip: "snip-strip", ready: "snip-strip", done: "snip-strip",
            ask: "snip-ask", recording: "snip-record", panel: "snip-panel"
        })
    // The one screen, on which a pixel is a unit.
    readonly property var screen: ({ virtualX: 0, virtualY: 0, width: 1920, height: 1080, devicePixelRatio: 1 })

    Component { id: snipC; FakeSnip {} }
    Component { id: winC; FakeWin {} }
    Component { id: appC; SnipApp {} }

    ShownCase {
        id: kase

        // Snip's windows as the last view left them, and its page's name.
        property var app: null
        property string page: ""

        name: "shown_snip"
        host: root
        looks: [Day.lk, Evening.lk]
        held: Shown.views
        named: []
        views: {
            const all = {};
            for (const name of Object.keys(Book.pages))
                all["snip-" + name] = { on: root.hosts[name] || "snip-editor", draw: (lk, tag) => drawn(lk, tag, name) };
            return all;
        }

        // The window that holds the parts of page `name`.
        function main(name) {
            const all = {
                "snip-bar": app.bar.bar, "snip-strip": app.strip.strip, "snip-ask": app.ask.question,
                "snip-record": app.record.bar, "snip-panel": app.panel.pane
            };
            return all[root.hosts[name]] || app.editor.editor;
        }
        // The page `name` of the book, its pictures drawn as the tests draw every one.
        function view(name) {
            const v = Kit.copy(Book.pages[name].view);
            v.frozen.forEach(f => f.src = Snips.picture);
            if (v.edit)
                v.edit.src = Snips.picture;
            return v;
        }
        // Page `name` at rest: its window as the picture tool takes it, and whose words show beside it.
        function drawn(lk, tag, name) {
            const at = Book.pages[name].editor;
            const snip = createTemporaryObject(snipC, root, at ? { place: at } : {});
            app = createTemporaryObject(appC, root, {
                snip: snip, tips: false, lk: lk, res: Snips.resOf(lk, tag), win: createTemporaryObject(winC, root), screens: [root.screen]
            });
            page = name;
            snip.page = view(name);
            const win = main(name);
            tryVerify(() => win.visible, 2000, "it shows");
            Pointer.through([win]);
            tryVerify(() => win.contentItem.width === win.width, 2000, "it has its size");
            verify(waitForPolish(win), "laid out");
            const body = win.contentItem.children[0];
            tryVerify(() => body.scale === 1 && body.opacity === 1 && body.y === 0, 2000, "it rests");
            const shows = [win.contentItem, win.contentItem, [win.width, win.height], null];
            if (name === "panel")
                return shows;
            const over = app.overlays.count > 0 ? [app.overlays.objectAt(0)] : [];
            const others = [app.hint, app.strip.strip].concat(over).filter(w => w !== win && w.visible);
            return shows.concat({ at: [win.x, win.y], still: over.length > 0, beside: others.map(w => [w.contentItem, w.x - win.x, w.y - win.y]) });
        }
        // The box around the points `all` of the editor's picture, from the item `from`.
        function lies(all, from) {
            const c = app.editor.canvas;
            const at = all.map(p => c.view.mapToItem(from, p.x * c.k, p.y * c.k));
            const [xs, ys] = [at.map(p => p.x), at.map(p => p.y)];
            const [x, y] = [Math.min(...xs), Math.min(...ys)];
            return [x, y, Math.max(...xs) - x, Math.max(...ys) - y].map(v => Math.round(v * 10) / 10);
        }
        // The part with the squares at its first and last corner; in the editor its two rows of keys, the sheet, and the
        // arrow or the cover on it.
        function unnamed(all, from) {
            const part = app.view.strip && app.overlays.count > 0 ? app.box(app.view.strip.part) : null;
            if (part) {
                const win = main(page);
                const [x, y, px] = [part.x - win.x, part.y - win.y, app.lk.shape.snip.handle_px];
                const end = (a, b) => [a - px / 2, b - px / 2, px, px];
                return { "drawn-part": [x, y, part.width, part.height], "drawn-from": end(x, y), "drawn-to": end(x + part.width, y + part.height) };
            }
            if (!app.view.edit)
                return {};
            const e = app.editor;
            const found = { "drawn-tools": [e.tools.keys], "drawn-inks": [e.tools.options], "drawn-sheet": [e.canvas.view] };
            const mark = e.canvas.marks.itemAt(0);
            if (mark.cover)
                found["drawn-cover"] = lies([mark.m.from, mark.m.to], from);
            else
                found["drawn-arrow"] = lies([].concat(...mark.lines()), from);
            return found;
        }
    }
}
