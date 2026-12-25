// Settings in the book's pictures (P14): each part lies where the picture tool takes it to be, and in the width that the
// tool gives the window no word of a pictured row is cut, in any of the book's languages and looks.
import QtQuick
import QtTest
import "fixtures/book.js" as Book
import "fixtures/settingslists.js" as Lists
import "fixtures/settingsparts.js" as Parts
import "fonts.js" as Fonts
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as Day
import "../../kx-theme/fixtures/look-et66-dark.js" as Evening

Item {
    id: root
    width: 200
    height: 100

    // The Arabic hint of Hold time as it was in P14, in the day look's font at its 2,048 units to the em, so every
    // letter is whole units wide; `wide` is its width in the font of the PC that takes the pictures.
    TextMetrics {
        id: ruler
        readonly property int wide: 54276
        font.family: Day.lk.look.arabic_fonts[0]
        font.pixelSize: 2048
        font.hintingPreference: Font.PreferNoHinting
        text: "المدة التي تبقى فيها الضغطة ثابتة قبل أن يعمل الضغط المطوّل."
    }

    SetCase {
        name: "settings_book"
        host: root

        readonly property var looks: [Day.lk, Evening.lk]
        readonly property string advanced: [names.ids.head, names.acts.advanced].join(".")

        // The view in language `tag` that shows the part `id`: the features', the page of the themes for a card of one, the
        // first page with that row, or for any other part the first with a next page and Advanced.
        function viewOf(tag, id) {
            if (id.startsWith(names.ids.theme))
                return withRow(tag, "ui.theme");
            if (id.startsWith([names.ids.row, names.subs.features, ""].join(".")))
                return Kit.copy(Lists.views[tag].features);
            if (id.startsWith(names.ids.row))
                return withRow(tag, id.slice(names.ids.row.length + 1));
            return main(tag).find(v => v.pages > 1 && v.hasAdvanced);
        }
        // The pages in language `tag` that no Advanced opened, and the first of them with the row `id`, an owner and a key.
        function main(tag) {
            return Kit.every(tag).filter(v => !v.advanced);
        }
        function withRow(tag, id) {
            return main(tag).find(v => v.rows.some(r => [r.owner, r.key].join(".") === id));
        }
        // The window in language `tag` and look `lk`, `wide` units wide and as high as usual.
        function wideAs(tag, lk, wide) {
            const [win, settings] = opened(tag, lk);
            settings.capped = true;
            settings.spotJson = JSON.stringify({ x: 0, y: 0, w: wide });
            win.place();
            win.read();
            return win;
        }
        // The drawn part `id` of `win`, on a view in language `tag` that has it, or on the one that shows.
        function drawn(win, tag, id) {
            show(win, viewOf(tag, id));
            return shown(win, id);
        }
        function shown(win, id) {
            const hits = Kit.all(win.contentItem, o => o.visible && o.Accessible.id === id);
            compare(hits.length, 1, id);
            return hits[0];
        }
        // The words of `o` that do not fit in their place, without the note under it unless `noted`.
        function cut(o, noted) {
            const foot = o.height - (noted ? 0 : o.band || 0);
            const said = Kit.all(o, t => t.visible && t.font !== undefined && !!t.text && t.mapToItem(o, 0, 0).y < foot);
            verify(said.length > 1, "a name and what is under it");
            return said.filter(t => t.truncated).map(t => t.text);
        }
        // Skips where the look `lk` draws in another font than the PC does that takes the pictures: a system may lack that
        // Windows font (fonts.js) or have it in another version, whose words are wider or narrower.
        function needs(lk) {
            const font = lk.look.arabic_fonts[0];
            Fonts.need([font], skip);
            if (font === ruler.font.family && Math.round(ruler.advanceWidth) !== ruler.wide)
                skip(font + " is another version here: " + ruler.advanceWidth);
        }
        // How far `o` in `win` is from `box`: its left and right end, its top and its height without the note under it.
        function away(win, o, [x, y, w, h]) {
            const b = Kit.box(win, o);
            const off = [b.x - x, b.x + b.w - x - w, b.y - y, b.h - (o.band || 0) - h];
            return off.map(d => Math.abs(d) > win.sh.page.fit_px ? d : 0);
        }

        function test_the_looks_are_the_books() {
            compare(looks.map(l => [l.look.id, l.dark ? "dark" : "light"]), Book.looks);
        }

        function test_each_part_lies_where_the_picture_tool_takes_it_to_be_data() {
            const wides = [...new Set(Book.parts.map(p => p.width))];
            return [].concat(...wides.map(w => Kit.langs.map(t => ({ tag: w + " " + t, lang: t, wide: w }))));
        }
        // Advanced is wider by its word, which only the window knows, so there its right end counts.
        function test_each_part_lies_where_the_picture_tool_takes_it_to_be(data) {
            const win = wideAs(data.lang, Day.lk, data.wide);
            for (const p of Book.parts.filter(p => p.width === data.wide)) {
                const off = away(win, drawn(win, data.lang, p.id), p.box);
                compare(p.id === advanced ? [0].concat(off.slice(1)) : off, [0, 0, 0, 0], p.id);
            }
        }

        // The cards of a choice, whose row readers do not hear.
        function test_each_card_lies_where_the_picture_tool_takes_it_to_be_and_holds_its_words_data() {
            const each = (l, t) => Book.cards.map(c => ({ tag: [l.look.id, t, c.width, c.row].join(" "), lk: l, lang: t, at: c }));
            return [].concat(...looks.map(l => [].concat(...Kit.langs.map(t => each(l, t)))));
        }
        function test_each_card_lies_where_the_picture_tool_takes_it_to_be_and_holds_its_words(data) {
            const win = wideAs(data.lang, data.lk, data.at.width);
            show(win, withRow(data.lang, data.at.row));
            const cards = Kit.all(win.page, o => o.visible && o.face !== undefined && o.tick !== undefined);
            compare(cards.map((o, n) => away(win, o, data.at.boxes[n])), data.at.boxes.map(() => [0, 0, 0, 0]));
            needs(data.lk);
            compare(cards.map(o => cut(o)), data.at.boxes.map(() => []));
        }

        // Keyboard parts, whose rows are lower than others.
        function test_each_part_of_the_keyboard_has_its_row_where_the_picture_tool_takes_it_to_be_data() {
            const each = (l, t) => Book.short.map(r => ({ tag: [l.look.id, t, r.width, r.id].join(" "), lk: l, lang: t, at: r }));
            return [].concat(...looks.map(l => [].concat(...Kit.langs.map(t => each(l, t)))));
        }
        function test_each_part_of_the_keyboard_has_its_row_where_the_picture_tool_takes_it_to_be(data) {
            const win = wideAs(data.lang, data.lk, data.at.width);
            show(win, Kit.copy(Parts.views[data.lang].parts));
            const row = shown(win, data.at.id);
            compare(away(win, row, data.at.box), [0, 0, 0, 0]);
            if (!data.at.pictured)
                return;
            needs(data.lk);
            compare(cut(row), []);
        }

        function test_no_word_of_a_pictured_row_is_cut_data() {
            const rows = Book.parts.filter(p => p.pictured && p.id.startsWith(names.ids.row));
            const each = (l, t) => rows.map(r => ({ tag: [l.look.id, t, r.width, r.id].join(" "), lk: l, lang: t, row: r }));
            return [].concat(...looks.map(l => [].concat(...Kit.langs.map(t => each(l, t)))));
        }
        function test_no_word_of_a_pictured_row_is_cut(data) {
            needs(data.lk);
            const win = wideAs(data.lang, data.lk, data.row.width);
            const row = drawn(win, data.lang, data.row.id);
            compare(win.width, data.row.width, "as wide as in the picture");
            compare(cut(row, Book.whole.includes(data.row.width)), []);
        }
    }
}
