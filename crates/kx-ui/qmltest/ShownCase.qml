// What the tests of the book's views share: each view is measured as it is drawn, its parts by their gate ids with the names
// that a reader hears, and held to the fixture that the picture tool reads. A view that is new or lies otherwise is
// printed after "SHOWN" as the fixture's own line, on the PC that takes the pictures.
import QtQuick
import "board.js" as Board
import "fonts.js" as Fonts
import "setkit.js" as Kit

SetCase {
    id: kase

    FontMetrics {
        id: metrics
    }

    // The looks of the book's pictures, and the views that the fixture holds.
    required property var looks
    required property var held
    // Each view by its name: its window and how it is drawn in a look and a language, which gives the item that holds its
    // parts, the one its boxes count from, that window's size where it is as large as what it holds, the bar's room under the
    // Voice panel, and for a window of Snip where it stands (`at`), whether the frozen ground lies under it (`still`), and the
    // items whose words show `beside` it, each with its way from there. `each` when a picture may begin within one of its
    // sentences.
    required property var views
    // The ids whose names say what the made-up lists hold, by how they begin.
    required property var named

    // Only offscreen on Windows are the letters as wide as in the fixture; elsewhere it is held to the names alone, and
    // a page that the words' widths fill takes the fixture's rows.
    readonly property bool placed: Qt.platform.os === "windows" && Qt.platform.pluginName === "offscreen"
    // How far a side may be from the fixture's, in units: a word is as long as the scale rounds its letters. Offscreen the
    // day look's Latin words stand in its second font; the tool itself reads the places from the screen.
    readonly property real near: 1.5

    // What the fixture calls the view `name` in look `lk` and language `lang`.
    function called(name, lk, lang) {
        return [name, [lk.look.id, lk.dark ? "dark" : "light"].join("-"), lang].join(" ");
    }
    // The box of `o` from the item `from`, to a tenth of a unit.
    function box(from, o, x, w) {
        const at = o.mapToItem(from, x || 0, 0);
        return [at.x, at.y, w === undefined ? o.width : w, o.height].map(v => Math.round(v * 10) / 10);
    }
    // Where the letters of the text `t` lie in it: from the left, and how wide.
    function letters(t) {
        const w = Math.min(t.width, t.contentWidth);
        const free = t.width - w;
        const at = { [Text.AlignRight]: free, [Text.AlignHCenter]: free / 2 };
        return [at[t.effectiveHorizontalAlignment] || 0, w];
    }
    // The same for each word of `t`; Arabic stays one line, as Latin names in it stand in an order of their own.
    function each(t) {
        const [start] = letters(t);
        if (/[\u0600-\u06ff]/.test(t.text))
            return [letters(t)];
        metrics.font = t.font;
        const wide = s => metrics.advanceWidth(s);
        const words = t.text.split(" ");
        return words.map((w, n) => [start + wide(words.slice(0, n).concat("").join(" ")), wide(w)]);
    }
    // A screen reader finds `o`, and so does the tool on the screen.
    function read(o) {
        return !o.Accessible.ignored && o.Accessible.role !== Accessible.NoRole;
    }
    // The parts among `all` that have no id, by the names that the fixture gives them, each an item, several that count as
    // one, or a box from the item `from`; a test adds its own. One that no reader finds is called "drawn-" and its name.
    function unnamed(all, from) {
        return {};
    }
    // The view that `of` tells in look `lk` and language `tag`, as the fixture holds one.
    function measured(of, lk, tag) {
        const [holder, from, size, room, snap] = of.draw(lk, tag);
        const all = Kit.all(holder, o => o !== holder && o.visible);
        const parts = {}, says = {};
        for (const o of all.filter(o => o.Accessible.id !== "" && o.width > 0)) {
            const id = o.Accessible.id;
            verify(read(o), id + " is read");
            parts[id] = box(from, o);
            if (named.some(start => id.startsWith(start) && !isNaN(id.slice(start.length))))
                says[id] = o.Accessible.name;
        }
        const others = unnamed(all, from);
        for (const name of Object.keys(others)) {
            const some = [].concat(others[name]);
            if (typeof some[0] === "number") {
                parts[name] = some;
                continue;
            }
            verify(name.startsWith("drawn-") || some.every(read), name + " is read");
            const at = some.map(o => box(from, o));
            const [x, y] = [0, 1].map(i => Math.min(...at.map(r => r[i])));
            const [right, end] = [0, 1].map(i => Math.max(...at.map(r => r[i] + r[i + 2])));
            parts[name] = [x, y, right - x, end - y].map(v => Math.round(v * 10) / 10);
            if (some.length === 1 && some[0].Accessible.name !== "")
                says[name] = some[0].Accessible.name;
        }
        const worded = o => o.contentWidth !== undefined && !!o.text;
        const lines = all.filter(worded).map(t => (of.each ? each(t) : [letters(t)]).map(at => box(from, t, ...at)));
        for (const [item, dx, dy] of snap ? snap.beside : []) {
            const other = Kit.all(item, o => o.visible).filter(worded).map(t => box(item, t, ...letters(t)));
            lines.push(other.map(([x, y, w, h]) => [x + dx, y + dy, w, h]));
        }
        const view = { on: of.on, parts: parts, says: says, words: [].concat(...lines) };
        const stands = snap ? { at: snap.at, still: snap.still } : {};
        return Object.assign(size ? { size: size } : {}, room ? { room: room } : {}, stands, view);
    }
    // How far any side in `a` is from the same one in `b`; what is not alike in both counts as far.
    function apart(a, b) {
        if (!b || a.length !== b.length)
            return Infinity;
        return Math.max(0, ...a.map((r, n) => Math.max(...r.map((v, i) => Math.abs(v - b[n][i])))));
    }
    function alike(a, b) {
        const names = o => Object.keys(o).sort();
        const [ours, theirs] = [names(a.parts), names(b.parts)];
        if (a.on !== b.on || a.still !== b.still || JSON.stringify([ours, a.says]) !== JSON.stringify([theirs, b.says]))
            return false;
        const lies = v => ours.map(k => v.parts[k]).concat([[].concat(v.size || [0, 0], v.room || [0, 0], v.at || [0, 0])]);
        return !placed || apart(lies(a), lies(b)) <= near && apart(a.words, b.words) <= near;
    }

    function test_each_view_lies_as_the_picture_tool_takes_it_to_data() {
        const all = [];
        for (const name of Object.keys(views))
            for (const lk of looks)
                for (const lang of Kit.langs)
                    all.push({ tag: called(name, lk, lang), of: views[name], lk: lk, lang: lang });
        return all;
    }
    function test_each_view_lies_as_the_picture_tool_takes_it_to(data) {
        if (placed)
            Fonts.need([data.lk.look.arabic_fonts[0]], skip);
        const now = measured(data.of, data.lk, data.lang);
        verify(Object.keys(now.parts).length > 0, "it has parts");
        const same = !!held[data.tag] && alike(now, held[data.tag]);
        if (!same)
            console.log("SHOWN " + JSON.stringify(data.tag) + ": " + JSON.stringify(now));
        verify(same, "as the fixture has it");
    }
    // A view that nobody draws any more would keep its old places.
    function test_the_fixture_holds_no_other_view() {
        const own = test_each_view_lies_as_the_picture_tool_takes_it_to_data().map(d => d.tag);
        compare(Object.keys(held).filter(k => own.indexOf(k) < 0), []);
    }
}
