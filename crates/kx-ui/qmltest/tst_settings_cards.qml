// The cards of the Look and Languages pages as the mock-up lays them out (P13 review I1, M2, M3, M4, M7;
// design/settings-pages.js lookView and langView, settings-parts.css .cards and .tc): the theme cards with no head in
// the mock-up's slots, the language key's head over its keys, each card's parts from its top, all of them whole at the
// most rows a page, a page left for a shorter one in silence, and one group a row for readers, the picture unheard.
import QtQuick
import QtTest
import "../qml"
import "fixtures/face.js" as Face
import "fixtures/ui-en.js" as En
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_cards"
        host: root

        // The most rows a page `[ui] page_rows` allows (`PAGE_ROWS` in settings.rs).
        readonly property int most: 10
        // The keyboard window the Settings window opens beside, as far as the language key's designs read it.
        property Component nearC: Component {
            QtObject {
                property var st: Face.states.en
            }
        }

        // The page in language `tag` that shows row `key`, drawn in `win` beside a keyboard window, and that row.
        function page(win, tag, key) {
            win.near = createTemporaryObject(nearC, root);
            const v = Kit.showing(tag, key, false);
            show(win, v);
            return [v, Kit.row(v, key)];
        }
        // The card of choice `c`, which readers hear as a radio button named after it.
        function card(win, c) {
            return control(win, c.label, Accessible.RadioButton);
        }
        // The top and the bottom of `o` as drawn in `k`, its scale included.
        function span(o, k) {
            return [o.mapToItem(k, 0, 0).y, o.mapToItem(k, 0, o.height).y];
        }
        // The picture of card `k`: its keyboards in miniature, or its key's cap.
        function art(k) {
            const cap = o => o.topColour !== undefined && o.hovered !== undefined;
            return Kit.all(k, o => o.visible && (o.picture !== undefined || cap(o)));
        }

        function test_the_theme_cards_have_no_head_and_keep_the_mock_up_slots() {
            const [win] = opened("en");
            const [, r] = page(win, "en", "theme");
            const [pg, n] = [win.sh.page, win.lk.shape.settings.cards.span];
            fuzzyCompare(win.page.slot, pg.slot_px[0], 1e-3, "the mock-up's slot");
            compare(Kit.texts(win.page, r.label).length, 0, "no head card");
            const line = rowOf(win, r);
            fuzzyCompare(line.height, n * pg.slot_px[0] + (n - 1) * pg.slot_px[1], 1e-3, "the cards' slots");
            fuzzyCompare(Kit.box(win, card(win, r.choices[0])).y, Kit.box(win, line).y, 1e-3, "the cards first");
            const [, k] = page(win, "en", "lang_key");
            compare(Kit.texts(win.page, k.label).length, 1, "the keys' head");
            const head = rowOf(win, k);
            verify(Kit.box(win, card(win, k.choices[0])).y >= Kit.box(win, head).y + win.page.slot, "the keys under it");
        }

        function test_each_cards_parts_start_at_its_top_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // Each card's picture starts past its padding at its top (.tc), so the pictures line up whatever the lines.
        function test_each_cards_parts_start_at_its_top(data) {
            const [win] = opened(data.tag);
            const pad = win.lk.shape.settings.cards.card_px[1];
            for (const key of ["theme", "lang_key"]) {
                const [, r] = page(win, data.tag, key);
                for (const c of r.choices) {
                    const k = card(win, c);
                    fuzzyCompare(span(art(k)[0], k)[0], pad, 1e-3, c.id + ": from its top");
                }
            }
        }

        function test_the_cards_stay_whole_at_the_most_rows_a_page_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // At the most rows a page, each card's picture shrinks so it, the name and the line stay whole inside the card,
        // the picture over the name, and the row above the footer.
        function test_the_cards_stay_whole_at_the_most_rows_a_page(data) {
            const [win] = opened(data.tag);
            win.pageRows = most;
            const [pad, tol] = [win.lk.shape.settings.cards.card_px[1], win.sh.page.fit_px];
            for (const key of ["theme", "lang_key"]) {
                const [v, r] = page(win, data.tag, key);
                const line = rowOf(win, r);
                const foot = Kit.box(win, Kit.texts(win.page, v.note)[0]).y;
                verify(Kit.box(win, line).y + line.height <= foot + tol, key + ": above the footer");
                for (const c of r.choices) {
                    const k = card(win, c);
                    const [name, said] = [Kit.texts(k, c.label)[0], Kit.texts(k, c.line)[0]];
                    for (const o of art(k).concat([name, said])) {
                        const [top, bottom] = span(o, k);
                        const at = c.id + ": " + top + " to " + bottom + " in " + k.height;
                        verify(top >= pad - tol && bottom <= k.height - pad + tol, at);
                    }
                    const pics = art(k);
                    const low = span(pics[pics.length - 1], k)[1];
                    verify(low <= span(name, k)[0] + tol, c.id + ": the picture over the name");
                    verify(!said.truncated && !name.truncated, c.id + ": read whole");
                }
            }
        }

        // A page left for one with fewer rows, in the turn the window changes, says nothing (failOnWarning).
        function test_a_page_left_for_a_shorter_one_says_nothing() {
            const [win] = opened("en");
            for (const key of ["theme", "lang_key"]) {
                const [v] = page(win, "en", key);
                const none = Kit.copy(v);
                none.rows = [];
                win.pageRows = most;
                show(win, none);
                win.pageRows = En.settings.pageRows;
                verify(waitForPolish(win), "laid out");
            }
        }

        // Readers hear each row's cards as one group named after the row, with its hint, in no group of that name; each
        // card is a radio button named after its choice, its picture's texts unheard (the mock-up's aria-hidden).
        function test_readers_hear_each_rows_cards_as_one_group() {
            const [win] = opened("en");
            for (const key of ["theme", "lang_key"]) {
                const [, r] = page(win, "en", key);
                const groups = Kit.all(win.page, o => heard(o, Accessible.Grouping) && o.Accessible.name === r.label);
                compare(groups.length, 1, key + ": one group");
                compare(groups[0].Accessible.description, r.hint, key + ": its hint");
                for (const c of r.choices) {
                    const k = card(win, c);
                    compare(Kit.all(groups[0], o => o === k).length, 1, c.id + ": in the group");
                    const said = Kit.all(k, o => o !== k && o.visible && o.text !== undefined && !o.Accessible.ignored);
                    compare(said.map(o => o.text), [], c.id + ": its picture unheard");
                }
            }
        }
    }
}
