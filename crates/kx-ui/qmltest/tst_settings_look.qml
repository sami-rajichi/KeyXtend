// The Look and Languages pages (P13, design/settings-pages.js lookView and langView): each theme's card draws its
// keyboard live in light and dark from that theme's tokens, a click picks it and the lit card follows the setting, the
// segments pick the mode, the language key's designs draw as its key and pick, each card shows its line and Light or
// dark its note, the cards fit a page alone, the top bar has no palette button, and Arabic flips text only.
import QtQuick
import QtTest
import "../qml"
import "fixtures/face.js" as Face
import "setkit.js" as Kit
import "pointer.js" as Pointer
import "../../kx-theme/fixtures/look-native-light-contrast.js" as Hc

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_look"
        host: root

        property Component uiC: Component {
            FakeUi {}
        }
        property Component kbWinC: Component {
            KbWindow {}
        }
        // The keyboard window the Settings window opens beside, as far as the language key's designs read it.
        property Component nearC: Component {
            QtObject {
                property var st: Face.states.en
            }
        }

        // The Look page in language `tag`, shown in `win`, and its Theme row.
        function look(win, tag) {
            const v = Kit.showing(tag, "theme", false);
            show(win, v);
            return [v, Kit.row(v, "theme")];
        }
        // The Languages page in `win`, beside a keyboard window showing the English layouts, and its design row.
        function langs(win, tag) {
            win.near = createTemporaryObject(nearC, root);
            const v = Kit.showing(tag, "lang_key", false);
            show(win, v);
            return [v, Kit.row(v, "lang_key")];
        }
        // The card of choice `c`, which readers hear as a radio button named after it.
        function card(win, c) {
            return control(win, c.label, Accessible.RadioButton);
        }
        // The keyboards in miniature on `item`, light then dark.
        function boards(item) {
            return Kit.all(item, o => o.visible && o.picture !== undefined);
        }
        // The keys of miniature `b`.
        function keys(b) {
            return Kit.all(b, o => o.fill !== undefined && o.topColour !== undefined);
        }

        // Every card draws its theme's plate, keys, skirts, caps and corners in light and in dark, from that theme's own
        // look, never the window's.
        function test_each_card_draws_its_theme_live_in_light_and_dark() {
            const [win, settings] = opened("en");
            const [, r] = look(win, "en");
            const looks = JSON.parse(settings.looks());
            compare(r.choices.map(c => c.id).sort(), Object.keys(looks).sort(), "a card per shipped theme");
            const cd = win.lk.shape.settings.cards;
            for (const c of r.choices) {
                const shown = boards(card(win, c));
                compare(shown.length, 2, c.id);
                [looks[c.id].light, looks[c.id].dark].forEach((pic, i) => {
                    const [b, at] = [shown[i], c.id + (i ? " dark" : " light")];
                    verify(Qt.colorEqual(b.color, pic.palette.plate), at + ": its plate");
                    fuzzyCompare(b.radius, pic.look.window_radius_px * cd.mini_corner[0], 1e-3, at);
                    const ks = keys(b);
                    compare(ks.length, cd.mini_rows.reduce((n, row) => n + row.reduce((m, k) => m + k.n, 0), 0), at);
                    for (const k of ks) {
                        verify(Qt.colorEqual(k.topColour, pic.palette[k.fill]), at + ": " + k.fill);
                        const skirt = pic.palette.skirt ? pic.palette.skirt[k.fill] : pic.palette[k.fill];
                        verify(Qt.colorEqual(k.skirt, skirt), at + ": its skirt");
                        compare(k.cap.kind, pic.look.cap.kind, at + ": its caps");
                    }
                    verify(ks.some(k => k.fill === "enter"), at + ": the accent key");
                });
                verify(!Qt.colorEqual(shown[0].color, shown[1].color), c.id + ": light and dark differ");
            }
        }

        // The gates pick each theme by its card's id, in any language; the language key's designs carry none.
        function test_each_theme_card_carries_its_gate_id() {
            for (const tag of Kit.langs) {
                const [win] = opened(tag);
                const [, r] = look(win, tag);
                for (const c of r.choices)
                    compare(card(win, c).Accessible.id, names.ids.theme + "." + c.id, tag + " " + c.id);
                const [, d] = langs(win, tag);
                for (const c of d.choices)
                    compare(card(win, c).Accessible.id, "", tag + " " + c.id);
            }
        }

        function test_a_card_click_picks_its_theme() {
            const [win, settings] = opened("en");
            const [, r] = look(win, "en");
            r.choices.forEach((c, i) => {
                mouseClick(card(win, c));
                compare(Kit.last(settings), Kit.said(names.acts.pick, r.owner, r.key, i), c.id);
            });
        }

        // The chosen card is checked, ringed and ticked; another view moves all three.
        function test_the_lit_card_follows_the_setting() {
            const [win] = opened("en");
            const [v, r] = look(win, "en");
            const cd = win.lk.shape.settings.cards;
            const lit = c => {
                const k = card(win, c);
                return [k.Accessible.checked, k.lit, k.tick.visible];
            };
            const on = r.choices.find(c => c.on);
            verify(on, "the setting shows");
            for (const c of r.choices)
                compare(lit(c), [c.on, c.on, c.on], c.id);
            const ring = card(win, on).face;
            compare(ring.border.width, cd.ring_px);
            verify(Qt.colorEqual(ring.border.color, win.lk.palette.ring), "the ring");
            const next = Kit.copy(v);
            const row = Kit.row(next, "theme");
            row.choices.forEach((c, i) => c.on = i === row.choices.length - 1);
            show(win, next);
            for (const c of row.choices)
                compare(lit(c), [c.on, c.on, c.on], c.id + " after");
        }

        function test_the_segments_pick_the_mode() {
            const [win, settings] = opened("en");
            const [v] = look(win, "en");
            const m = Kit.row(v, "mode");
            mouseClick(control(win, m.choices[1].label, Accessible.RadioButton));
            compare(Kit.last(settings), Kit.said(names.acts.pick, m.owner, m.key, 1));
        }

        // Each design shows the keyboard's own language key: its modifier cap and the face that design draws, with the
        // layouts the keyboard shows; a click picks it.
        function test_the_language_keys_draw_each_design_and_pick() {
            const [win, settings] = opened("en");
            const [, r] = langs(win, "en");
            const p = win.lk.palette;
            const lang = Face.states.en.lang;
            compare(r.choices.length, 3);
            r.choices.forEach((c, i) => {
                const k = card(win, c);
                const faces = Kit.all(k, o => o.host !== undefined && o.clips !== undefined);
                compare(faces.length, 1, c.id + ": the key's face");
                compare(faces[0].host.design, c.id);
                const cap = Kit.all(k, o => o.topColour !== undefined && o.hovered !== undefined)[0];
                verify(Qt.colorEqual(cap.topColour, p.key_mod), c.id + ": a modifier's cap");
                verify(Kit.texts(k, lang.cur.short).length >= 1, c.id + ": the current layout");
                compare(k.Accessible.checked, c.on, c.id);
                mouseClick(k);
                compare(Kit.last(settings), Kit.said(names.acts.pick, r.owner, r.key, i), c.id);
            });
            const carousel = card(win, r.choices[0]);
            for (const side of [lang.prev, lang.next])
                verify(Kit.texts(carousel, side.short).length === 1, "the Carousel's " + side.short);
        }

        // With no keyboard to read, each design still shows its cap and name, with no layout.
        function test_a_design_shows_without_the_keyboard() {
            const [win] = opened("en");
            const v = Kit.showing("en", "lang_key", false);
            show(win, v);
            for (const c of Kit.row(v, "lang_key").choices) {
                const k = card(win, c);
                compare(Kit.all(k, o => o.host !== undefined && o.clips !== undefined).length, 0, c.id);
                verify(Kit.texts(k, c.label).length === 1, c.id);
            }
        }

        function test_each_card_shows_its_line_under_its_name_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // Under each card's name, its line (lookView .tg, langView l.lk): dim, read whole, from the language's side.
        function test_each_card_shows_its_line_under_its_name(data) {
            const [win] = opened(data.tag);
            const tol = win.sh.page.fit_px;
            const y = (o, k) => o.mapToItem(k, 0, 0).y;
            for (const page of [() => look(win, data.tag), () => langs(win, data.tag)]) {
                const [, r] = page();
                for (const c of r.choices) {
                    verify(!!c.line, c.id + ": the hub gives its line");
                    const k = card(win, c);
                    const [name, line] = [Kit.texts(k, c.label)[0], Kit.texts(k, c.line)[0]];
                    verify(!!line, c.id + ": it shows");
                    verify(y(line, k) >= y(name, k) + name.height - tol, c.id + ": under its name");
                    verify(y(line, k) + line.height <= k.height + tol, c.id + ": inside its card");
                    verify(Qt.colorEqual(line.color, win.lk.palette.pop_muted), c.id + ": dim");
                    verify(!line.truncated, c.id + ": read whole");
                    compare(line.horizontalAlignment, data.tag === "ar" ? Text.AlignRight : Text.AlignLeft, c.id);
                }
            }
        }

        function test_the_look_note_sits_under_the_mode_row_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // Under Light or dark, the note that the top bar's sun and moon switch too (lookView .intro.dim): dim, read
        // whole, from the language's side, between the row's card and the footer.
        function test_the_look_note_sits_under_the_mode_row(data) {
            const [win] = opened(data.tag);
            const [v] = look(win, data.tag);
            const m = Kit.row(v, "mode");
            verify(!!m.aside, "the hub gives it");
            const notes = Kit.texts(win.page, m.aside);
            compare(notes.length, 1, "it shows once");
            const [n, line, foot] = [notes[0], rowOf(win, m), Kit.texts(win.page, v.note)[0]];
            const tol = win.sh.page.fit_px;
            verify(Kit.box(win, n).y >= Kit.box(win, line).y + line.slot - tol, "under the row's card");
            verify(Kit.box(win, n).y + n.height <= Kit.box(win, foot).y + tol, "above the footer");
            verify(Qt.colorEqual(n.color, win.lk.palette.legend_2_plate), "dim on the plate");
            verify(!n.truncated, "read whole");
            compare(n.horizontalAlignment, data.tag === "ar" ? Text.AlignRight : Text.AlignLeft);
        }

        // The cards alone on a page, as three or one slots a page give them, stay whole above the footer;
        // the slots and the view change in one turn, as a page that turns may, and nothing warns.
        function test_the_cards_alone_on_a_page_stay_above_the_footer() {
            const [win] = opened("en");
            const [v] = look(win, "en");
            const tol = win.sh.page.fit_px;
            const bottom = o => Kit.box(win, o).y + o.height;
            for (const rows of [3, 1]) {
                win.pageRows = rows;
                const alone = Kit.copy(v);
                alone.rows = alone.rows.filter(r => r.key === "theme");
                show(win, alone);
                const line = rowOf(win, alone.rows[0]);
                verify(bottom(line) <= Kit.box(win, Kit.texts(win.page, v.note)[0]).y + tol, rows + ": above the footer");
                for (const c of alone.rows[0].choices)
                    verify(bottom(card(win, c)) <= bottom(line) + tol, rows + " " + c.id + ": inside its row");
            }
        }

        function test_the_palette_button_is_gone_from_the_top_bar() {
            const ui = createTemporaryObject(uiC, root);
            const win = createTemporaryObject(kbWinC, root, { ui: ui, keyboard: createTemporaryObject(kbC, root) });
            Pointer.through([win]);
            win.visible = true;
            verify(waitForPolish(win), "laid out");
            const ids = Kit.all(win.contentItem, o => o.visible && !!o.Accessible.id && o.Accessible.id.startsWith("bar.")).map(o => o.Accessible.id);
            compare(ids.filter(id => id === "bar.theme"), [], "no palette button");
            for (const part of ["grip", "mode", "smaller", "bigger", "minimise", "close"])
                verify(ids.indexOf("bar." + part) >= 0, part + " stays");
            win.visible = false;
        }

        // Cards and keys keep their places in Arabic; only their names read from the right (ADR-0020).
        function test_arabic_flips_text_only() {
            const [win] = opened("ar");
            const x = o => o.mapToItem(win.page, 0, 0).x;
            for (const page of [() => look(win, "ar"), () => langs(win, "ar")]) {
                const [, r] = page();
                verify(!win.contentItem.LayoutMirroring.enabled);
                const shown = r.choices.map(c => card(win, c));
                for (let i = 1; i < shown.length; i++)
                    verify(x(shown[i]) > x(shown[i - 1]), r.key + ": the hub's order from the left");
                for (const c of r.choices)
                    compare(Kit.texts(win.page, c.label)[0].horizontalAlignment, Text.AlignRight, c.label);
                const lit = shown[r.choices.findIndex(c => c.on)];
                verify(lit.tick.mapToItem(lit, 0, 0).x > lit.width / 2, "the tick keeps its corner");
            }
        }

        // High contrast: each card, its name, line, ring and tick and the page's note take the system colours; the
        // pictures keep their themes'.
        function test_high_contrast_cards_take_the_system_colours() {
            const [win, settings] = opened("en", Hc.lk);
            const [v, r] = look(win, "en");
            const p = Hc.lk.palette;
            const looks = JSON.parse(settings.looks());
            const note = Kit.texts(win.page, Kit.row(v, "mode").aside)[0];
            verify(Qt.colorEqual(note.color, p.legend_2_plate), "the note");
            for (const c of r.choices) {
                const k = card(win, c);
                verify(Qt.colorEqual(k.face.color, p.pop_bg), c.id);
                verify(Qt.colorEqual(Kit.texts(k, c.label)[0].color, p.pop_ink), c.id + ": its name");
                verify(Qt.colorEqual(Kit.texts(k, c.line)[0].color, p.pop_muted), c.id + ": its line");
                verify(Qt.colorEqual(k.face.border.color, c.on ? p.ring : p.pop_line), c.id + ": its edge");
                verify(Qt.colorEqual(boards(k)[0].color, looks[c.id].light.palette.plate), c.id + ": its own picture");
            }
            const tick = card(win, r.choices.find(c => c.on)).tick;
            verify(Qt.colorEqual(tick.color, p.badge_bg), "the tick");
        }
    }
}
