// Compare's Summary over the hub's views: each model's numbers in its columns with the texts it read under its name,
// five to a page with the pager, one line when none read, each name read from the right in Arabic while the columns
// keep their places, every page fitting with no scroll, and its button beside Compare again on the results, in
// English, French and Arabic.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "voicekit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    VoiceFit {
        name: "voicepanel_summary"
        host: root

        function langs_data() {
            return ["en", "fr", "ar"].map(t => ({ tag: t, t: t }));
        }
        // The shown column heads, as readers find them.
        function heads(box) {
            return Board.all(box.contentItem, o => o.visible && o.Accessible.role === Accessible.ColumnHeader);
        }
        // Row `r`'s number cells, left to right on screen.
        function cells(r) {
            const e = r.entry;
            const all = [e.wrong, e.wait, e.memory].map(c => Kit.only(Kit.texts(r, c)));
            return all.map(o => rect(r.host, o).x);
        }

        function test_each_model_shows_its_numbers_and_the_texts_it_read_data() {
            return langs_data();
        }
        function test_each_model_shows_its_numbers_and_the_texts_it_read(d) {
            const box = make("summary", d.t);
            const v = box.view;
            compare(Kit.texts(box.contentItem, v.title).length, 1, "its title");
            compare(heads(box).map(o => o.text), [v.sheet.head[0], v.sheet.under].concat(v.sheet.head.slice(1)));
            const all = rows(box);
            compare(all.map(r => r.Accessible.name), v.sheet.rows.map(r => r.name), "best first");
            compare(all.map(r => r.Accessible.description), v.sheet.rows.map(r => r.texts), "the texts it read");
            for (const [at, r] of v.sheet.rows.entries())
                for (const cell of [r.wrong, r.wait, r.memory])
                    compare(Kit.texts(all[at], cell).length, 1, r.name + ": " + cell);
            verify(all.every(r => !r.Accessible.checkable), "no tick box");
            compare(heard(box.contentItem, v.line).length, 1, "what Compare keeps");
            compare(buttons(box.foot).length, 0, "no footer button");
            mouseClick(all[0]);
            mouseClick(one(box, "voice.back"));
            compare(acts(box), ["act button back 0 " + box.round], "a row takes no click; Back returns to Compare");
            box.visible = false;
        }

        function test_six_models_page_five_then_one_data() {
            return langs_data();
        }
        function test_six_models_page_five_then_one(d) {
            const box = make("summary", d.t);
            compare(rows(box).length, box.per, "five on the first page");
            compare(Kit.texts(box.contentItem, box.ui.pageText(1, 2)).length, 1, "page 1 of 2");
            verify(!one(box, "voice.page-back").enabled, "no page before the first");
            mouseClick(one(box, "voice.page-on"));
            compare(acts(box), ["act page  1 " + box.round]);
            const more = make("summaryMore", d.t);
            compare(rows(more).map(r => r.Accessible.name), more.view.sheet.rows.map(r => r.name), "one on the last");
            const list = o => Board.all(o.contentItem, n => n.Accessible.id === "voice.list")[0];
            compare(list(more).height, list(box).height, "a short page keeps its height");
            box.visible = more.visible = false;
        }

        function test_with_no_text_read_one_line_shows_data() {
            return langs_data();
        }
        function test_with_no_text_read_one_line_shows(d) {
            const box = make("summaryEmpty", d.t);
            compare(heard(box.contentItem, box.view.sheet.empty).length, 1, "one line");
            compare(rows(box).length, 0, "no row");
            compare(heads(box).length, 0, "no column heads");
            box.visible = false;
        }

        function test_arabic_reads_each_name_from_the_right_as_columns_keep_their_places_data() {
            return langs_data();
        }
        // Arabic flips text only (ADR-0020): names, lines and the model's head read from the right; each number stays
        // in its column.
        function test_arabic_reads_each_name_from_the_right_as_columns_keep_their_places(d) {
            const box = make("summary", d.t);
            const way = d.t === "ar" ? Text.AlignRight : Text.AlignLeft;
            for (const r of rows(box)) {
                const ways = [r.nameText, r.lineText].map(o => o.effectiveHorizontalAlignment);
                compare(ways, [way, way], r.name);
            }
            compare(heads(box).slice(0, 2).map(o => o.effectiveHorizontalAlignment), [way, way], "the model's heads");
            const xs = cells(rows(box)[0]);
            compare(xs, xs.slice().sort((a, b) => a - b), "words wrong, wait, then memory, left to right");
            box.visible = false;
        }

        function test_each_page_fits_with_no_scroll_data() {
            const all = [];
            for (const t of ["en", "fr", "ar"])
                for (const name of ["summary", "summaryMore", "summaryEmpty"])
                    all.push({ tag: name + " " + t, name, t });
            return all;
        }
        // The table's longest names and widest numbers show whole, and the rows lie inside the page.
        function test_each_page_fits_with_no_scroll(d) {
            const box = make(d.name, d.t);
            uncut(box);
            for (const r of rows(box))
                within(box, r, r.name);
            box.visible = false;
        }

        function test_the_results_hold_the_summary_beside_compare_again_with_no_scroll_data() {
            return langs_data();
        }
        // Compare again, the Summary and Use side by side in the footer, none over another or past the panel.
        function test_the_results_hold_the_summary_beside_compare_again_with_no_scroll(d) {
            const box = make("results", d.t);
            uncut(box);
            const all = buttons(box.foot).map(b => rect(box, b));
            compare(all.length, 3, "three buttons");
            for (let i = 1; i < all.length; i++)
                verify(all[i - 1].x + all[i - 1].w <= all[i].x + 0.5, "button " + i + " clears the one before");
            verify(all[0].x >= -0.5 && all[2].x + all[2].w <= box.width + 0.5, "inside the panel");
            box.visible = false;
        }
    }
}
