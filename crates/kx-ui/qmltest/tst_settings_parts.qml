// Arrange shortcuts and Keyboard parts over a stand-in Settings object (P13): a tile click ticks and numbers, Clear and
// Save order dim with no ticks, readers hear the saved line, the sub-page shows its crumb and Back, the parts' switches
// drive the preview and their words fit in each language, each hidden part leaves the keyboard's top bar and the lane
// gains room, a newer section shows read-only, Arabic flips text only, and high contrast takes the system's colours.
import QtQuick
import QtTest
import "../qml"
import "fixtures/settingsparts.js" as Fix
import "fixtures/ui-en.js" as En
import "fixtures/words.js" as Words
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light-contrast.js" as Hc
import "../../kx-theme/fixtures/look-et66-light.js" as Et

Item {
    id: root
    width: 200
    height: 100

    Component { id: uiC; FakeUi {} }
    Component { id: kbC; FakeKeyboard {} }
    Component { id: kbWinC; KbWindow {} }

    SetCase {
        name: "settings_parts"
        host: root

        // View `name` in language `tag`, a copy.
        function fix(tag, name) {
            return Kit.copy(Fix.views[tag][name]);
        }
        // The drawn tiles on the page shown, in order.
        function tiles(win) {
            return Kit.all(win.page, o => o.visible && o.tile !== undefined && !!o.tile).sort((a, b) => Kit.box(win, a).x - Kit.box(win, b).x || Kit.box(win, a).y - Kit.box(win, b).y);
        }

        function test_a_tile_click_ticks_and_the_ticked_show_their_numbers() {
            const [win, settings] = opened("en");
            const v = fix("en", "arrange");
            show(win, v);
            const first = v.arrange.tiles[0];
            const tile = control(win, first.label, Accessible.CheckBox);
            verify(!tile.Accessible.checked, "not ticked yet");
            mouseClick(tile);
            compare(Kit.last(settings), Kit.said(names.acts.tile, "", first.id, 0));
            const t = fix("en", "ticked");
            show(win, t);
            for (const ticked of t.arrange.tiles.filter(x => x.number !== null)) {
                const b = control(win, ticked.label, Accessible.CheckBox);
                verify(b.Accessible.checked, ticked.label);
                compare(Kit.texts(b, String(ticked.number)).length, 1, "its number shows");
            }
        }

        function test_clear_and_save_order_dim_with_no_ticks_and_ask_with_some() {
            const [win, settings] = opened("en");
            const v = fix("en", "arrange");
            show(win, v);
            dead(settings, control(win, v.arrange.clear.name, Accessible.Button), "Clear");
            dead(settings, control(win, v.arrange.save.name, Accessible.Button), "Save order");
            const t = fix("en", "ticked");
            show(win, t);
            mouseClick(control(win, t.arrange.save.name, Accessible.Button));
            compare(Kit.last(settings), Kit.said(names.acts.save, "", "", 0));
            mouseClick(control(win, t.arrange.clear.name, Accessible.Button));
            compare(Kit.last(settings), Kit.said(names.acts.clear, "", "", 0));
            compare(Kit.texts(win.page, t.note).length, 0, "Clear takes the footer note's place");
        }

        function test_the_line_says_saved_and_ghosts_keep_the_grid() {
            const [win] = opened("en");
            show(win, fix("en", "arrange"));
            // The first cell's width and place, read now: a new view draws new tiles.
            const first = tiles(win)[0], full = [first.width, Kit.box(win, first).y];
            const s = fix("en", "saved");
            show(win, s);
            compare(Kit.texts(win.page, s.arrange.line).length, 1, "the saved line");
            const two = fix("en", "second");
            show(win, two);
            const some = tiles(win);
            compare(some.length, two.arrange.tiles.length);
            compare(some[0].width, full[0], "a short page keeps the grid's cells");
            compare(Kit.box(win, some[0]).y, full[1]);
        }

        function test_the_sub_page_shows_its_crumb_and_back() {
            const [win, settings] = opened("en");
            for (const name of ["arrange", "parts"]) {
                const v = fix("en", name);
                show(win, v);
                compare(Kit.texts(win.page, v.sub.name).length, 1, name + "'s crumb");
                mouseClick(control(win, v.names.back, Accessible.Button));
                compare(Kit.last(settings), Kit.said(names.acts.back, "", "", 0));
            }
        }

        function test_each_part_flips_and_the_preview_follows() {
            const [win, settings] = opened("en");
            const v = fix("en", "parts");
            show(win, v);
            for (const r of v.parts.rows) {
                mouseClick(control(win, r.label, Accessible.Button));
                compare(Kit.last(settings), Kit.said(names.acts.part, r.owner, r.key, 0), r.key);
            }
            const pv = Kit.all(win.page, o => o.preview !== undefined && o.visible)[0];
            compare(pv.chips, v.parts.preview.words.length, "the lane's chips");
            verify(pv.sideShown && pv.menuShown && pv.sizesShown, "every part shows");
            compare(Kit.texts(win.page, v.parts.preview.room).length, 1, "the room");
            const off = fix("en", "off");
            show(win, off);
            verify(!pv.sideShown && !pv.menuShown && !pv.sizesShown, "the hidden parts go");
            verify(pv.chips > v.parts.preview.words.length, "the lane gains room");
            const side = off.parts.rows[off.parts.rows.length - 1];
            compare(Kit.texts(win.page, side.hint).length, 1, "the tray opens Settings");
        }

        // Each part's name and hint fit uncut in each language, shown and hidden, the word-actions hint the longest.
        function test_each_parts_words_fit_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        function test_each_parts_words_fit(data) {
            const [win] = opened(data.tag);
            for (const name of ["parts", "off"]) {
                show(win, fix(data.tag, name));
                fits(win, data.tag + " " + name);
            }
            // A wider font's note (P15), here half as long again, wraps to a hint's lines and keeps its words.
            const v = fix(data.tag, "parts"), pv = v.parts.preview;
            const words = pv.note.split(" ");
            pv.note += " " + words.slice(0, words.length / 2).join(" ");
            show(win, v);
            fits(win, data.tag + " long note");
        }

        // The preview draws a size letter per preset the keyboard has, in the keyboard's font, and lights the one now.
        function test_the_preview_letters_follow_the_keyboard_s_presets() {
            const [win] = opened("en");
            const v = fix("en", "parts");
            show(win, v);
            const pv = Kit.all(win.page, o => o.preview !== undefined && o.visible)[0];
            compare(pv.sized, v.parts.preview.letters.length, "every size while no keyboard shows");
            win.page.board = { preset: 1, presets: [1, 1.25] };
            verify(waitForPolish(win), "laid out");
            compare(pv.sized, 2, "one per preset");
            const lit = Kit.all(pv, o => o.visible && o.lit === true && o.modelData !== undefined);
            compare(lit.map(o => o.modelData), [v.parts.preview.letters[1]], "the size now");
            // ET66's Latin and Arabic fonts differ, so the letters' font tells which one they take.
            const [ar] = opened("ar", Et.lk);
            const a = fix("ar", "parts");
            show(ar, a);
            const fam = ar.res.fam;
            verify(fam.ui !== fam.latin, "two fonts");
            compare(Kit.texts(ar.page, a.parts.preview.letters[0])[0].font.family, fam.ui, "the keyboard's Arabic font");
        }

        // A section a newer version saved dims its tiles and Save order, and the read-only note keeps Clear's place.
        function test_a_newer_section_shows_its_tiles_read_only() {
            const [win, settings] = opened("en");
            const v = fix("en", "newer");
            show(win, v);
            verify(v.readOnly, "plan edge 4");
            compare(Kit.texts(win.page, v.note).length, 1, "the read-only note");
            compare(Kit.all(win.page, o => o.visible && o.Accessible.name === v.arrange.clear.name).length, 0, "no Clear");
            dead(settings, control(win, v.arrange.save.name, Accessible.Button), "Save order");
            dead(settings, control(win, v.arrange.tiles[0].label, Accessible.CheckBox), "a tile");
        }

        // Each hidden part leaves the keyboard's top bar, and the chip lane, with chips so its menu button shows, takes
        // the room the size and menu buttons leave; the windows lay out unshown.
        function test_each_hidden_part_leaves_the_top_bar_and_the_lane_widens() {
            const lane = bar => {
                const settings = Kit.copy(En.settings);
                settings.bar = bar;
                const ui = createTemporaryObject(uiC, root, { settings: settings, lane: Words.lanes.chips });
                const kb = createTemporaryObject(kbC, root);
                const kw = createTemporaryObject(kbWinC, root, { ui: ui, keyboard: kb });
                return [Kit.all(kw.contentItem, o => o.stopped !== undefined && o.open !== undefined)[0], kw];
            };
            // Each part's buttons by their gate ids: the light or dark one, the size ones and the words menu's.
            const ids = { mode: id => id.startsWith("bar.mode"), sizes: id => id === "bar.bigger", wordMenu: id => id === "words.menu" };
            const shown = (w, part) => Kit.all(w.contentItem, o => o.visible && ids[part](String(o.Accessible.id))).length;
            const all = { sizes: true, mode: true, wordMenu: true };
            const [wide, kw] = lane(all);
            for (const part in ids) {
                compare(shown(kw, part), 1, part + " shows");
                const [, hid] = lane(Object.assign({}, all, { [part]: false }));
                compare(shown(hid, part), 0, part + " goes");
            }
            const [wider] = lane({ sizes: false, mode: true, wordMenu: false });
            verify(wider.width > wide.width, "the lane widens: " + wider.width + " > " + wide.width);
        }

        // The saved line is a status: readers hear it as Save order takes, since the window keeps the focus.
        function test_the_saved_line_is_announced_as_it_comes() {
            const [win] = opened("en");
            show(win, fix("en", "ticked"));
            const arrange = Kit.all(win.page, o => o.visible && o.announce !== undefined && o.gridY !== undefined)[0];
            const told = [];
            arrange.announce = said => told.push(said);
            const s = fix("en", "saved");
            show(win, s);
            compare(told, [s.arrange.line]);
            show(win, s);
            compare(told.length, 1, "once");
        }

        // Arabic reads each text from the right in its place; the grid keeps its order and nothing mirrors.
        function test_arabic_flips_text_only() {
            const [en] = opened("en");
            show(en, fix("en", "arrange"));
            const left = tiles(en).map(t => Kit.box(en, t).x);
            const [ar] = opened("ar");
            const v = fix("ar", "arrange");
            show(ar, v);
            compare(tiles(ar).map(t => Kit.box(ar, t).x), left, "the tiles keep their places");
            verify(!ar.page.LayoutMirroring.enabled, "no mirroring");
            compare(tiles(ar)[0].tile.id, v.arrange.tiles[0].id, "the first tile stays first");
            show(ar, fix("ar", "parts"));
            const line = Kit.texts(ar.page, fix("ar", "parts").parts.rows[0].label)[0];
            compare(line.horizontalAlignment, Text.AlignRight, "Arabic reads from the right");
        }

        // Edge 15: high contrast draws the tiles, badges and preview in the system's colours.
        function test_high_contrast_takes_the_system_colours() {
            const [win] = opened("en", Hc.lk);
            const t = fix("en", "ticked");
            show(win, t);
            const p = Hc.lk.palette;
            const badge = Kit.all(win.page, o => o.visible && o.badge !== undefined && o.badge)[0];
            verify(Qt.colorEqual(badge.color, p.badge_bg), "the badge, in Highlight");
            show(win, fix("en", "parts"));
            const pv = Kit.all(win.page, o => o.preview !== undefined && o.visible)[0];
            verify(Qt.colorEqual(pv.plate, p.plate), "the mini plate, the system's");
        }
    }
}
