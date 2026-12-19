// Translate into over a stand-in Settings object (P13): the band shows the strip as it will look, Translate
// wearing the chosen language's badge and tip (none while tips are off), hidden from readers; the languages are radio
// rows named by language, a click picks one and the chosen one is ticked; no text is cut in any language on any page, a
// full page included, and the band's words and strip stay inside it; Arabic flips text only; and high contrast takes the
// system's colours.
import QtQuick
import QtTest
import "../qml"
import "fixtures/settingstranslate.js" as Fix
import "fixtures/settingslists.js" as Lists
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light-contrast.js" as Hc

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_translate"
        host: root

        // View `name` in language `tag`, a copy.
        function fix(tag, name) {
            return Kit.copy(Fix.views[tag][name]);
        }
        // The drawn band in `win`.
        function band(win) {
            return Kit.all(win.page, o => o.visible && o.aimed !== undefined && o.tip !== undefined)[0];
        }
        // The drawn language rows in `win`.
        function rows(win) {
            return Kit.all(win.page, o => o.visible && o.radio === true);
        }
        // The drawn row of language `r`.
        function rowOf(win, r) {
            return control(win, r.name, Accessible.RadioButton);
        }
        // The keycaps on the band's strip.
        function caps(win) {
            return Kit.all(band(win), o => o.chip !== undefined && o.badge !== undefined);
        }
        // The texts in `win` cut, past their width or out of the window, as drawn, a shrunk row's included.
        function cut(win) {
            const tol = win.sh.page.fit_px;
            const said = Kit.all(win.contentItem, o => o.visible && o.font !== undefined && !!o.text);
            const out = o => {
                const [a, b] = [o.mapToItem(win.contentItem, 0, 0), o.mapToItem(win.contentItem, o.width, o.height)];
                return a.x < -tol || a.y < -tol || b.x > win.width + tol || b.y > win.height + tol;
            };
            return said.filter(o => o.truncated || o.contentWidth > o.width + tol || out(o)).map(o => o.text);
        }
        // The rows and the texts in them that run past the footer's top, or out of their row, in `win`.
        function spilled(win) {
            const tol = win.sh.page.fit_px;
            const foot = Kit.box(win, Kit.all(win.page, o => o.pager !== undefined && o.lead !== undefined)[0]).y;
            const out = (r, o) => o.mapToItem(r, 0, 0).y < -tol || o.mapToItem(r, 0, o.height).y > r.height + tol;
            const words = r => Kit.all(r, o => o.visible && o.font !== undefined && !!o.text && out(r, o));
            const low = rows(win).filter(r => Kit.box(win, r).y + r.height > foot + tol);
            return low.map(r => r.Accessible.name).concat(rows(win).reduce((all, r) => all.concat(words(r).map(o => o.text)), []));
        }

        function test_the_page_is_named_as_the_hub_names_it() {
            compare(fix("en", "none").sub.id, names.subs.translate);
        }

        function test_the_band_shows_the_strip_with_translates_badge_and_tip_hidden_from_readers() {
            const [win] = opened("en");
            const v = fix("en", "chosen");
            show(win, v);
            const b = band(win);
            for (const t of [v.translate.band.title, v.translate.band.hint])
                compare(Kit.texts(b, t).length, 1, t);
            const aimed = v.translate.band.caps.find(c => !!c.badge);
            verify(b.aimed && b.aimed.badge.visible, "Translate wears the badge");
            compare(Kit.texts(b.aimed.badge, aimed.badge).length, 1, "the code in capitals");
            verify(b.tip.visible, "the tip shows");
            compare(Kit.texts(b.tip, aimed.tip).length, 1, "it names the language");
            verify(Kit.box(win, b.tip).y + b.tip.height <= Kit.box(win, b.aimed).y + b.aimed.inset, "over its keycap");
            compare(caps(win).length, v.translate.band.caps.length, "every keycap");
            compare(caps(win).filter(k => heard(k)).length, 0, "readers skip the strip");
            show(win, fix("en", "none"));
            verify(!band(win).aimed && !band(win).tip.visible, "none chosen: no badge, no tip");
            compare(caps(win).filter(k => k.badge.visible).length, 0);
        }

        // A target the keyboard's language has no name for: the badge alone, as the live keycap shows it.
        function test_a_target_with_no_name_wears_the_badge_with_no_tip() {
            const [win] = opened("en");
            const v = fix("en", "chosen");
            v.translate.band.caps.find(c => !!c.badge).tip = "";
            show(win, v);
            const b = band(win);
            verify(b.aimed && b.aimed.badge.visible, "the badge shows");
            verify(!b.tip.visible, "no empty tip");
        }

        // With button tips off the live strip shows no tip, so neither does its picture: the badge alone, live.
        function test_with_tips_off_the_band_wears_the_badge_with_no_tip() {
            const [win] = opened("en");
            show(win, fix("en", "chosen"));
            const b = band(win);
            verify(b.tip.visible, "on, the tip shows");
            win.tips = false;
            verify(b.aimed && b.aimed.badge.visible, "the badge shows");
            verify(!b.tip.visible, "off, no tip");
            win.tips = true;
            verify(b.tip.visible, "on again, it shows");
        }

        function test_rows_are_radios_named_by_language_and_a_click_picks_one() {
            const [win, settings] = opened("en");
            const v = fix("en", "none");
            show(win, v);
            compare(rows(win).length, v.translate.rows.length, "a page of rows");
            for (const r of v.translate.rows) {
                const row = rowOf(win, r);
                verify(!row.Accessible.checked, r.code);
                // The window's language's own row names it twice, as the mock-up does.
                const said = [r.badge, r.own, r.name, r.yours].filter(t => !!t);
                for (const t of said)
                    compare(Kit.texts(row, t).length, said.filter(s => s === t).length, r.code + ": " + t);
            }
            verify(v.translate.rows.some(r => !!r.yours), "the fixture tags one");
            const pick = Fix.views.en.chosen.translate.rows.find(r => r.on);
            mouseClick(rowOf(win, pick));
            compare(Kit.last(settings), Kit.said(names.acts.lang, "", pick.code, 0));
            const c = fix("en", "chosen");
            show(win, c);
            const on = rowOf(win, pick);
            verify(on.Accessible.checked, "the chosen one");
            verify(Qt.colorEqual(on.fill, win.lk.palette.pop_sel), "on the selection");
            compare(Kit.all(on, o => o.visible && o.px !== undefined && o.base !== undefined).length, 1, "its tick");
            const n = settings.calls.length;
            mouseClick(on);
            compare(settings.calls.length, n, "the chosen one asks nothing");
        }

        function test_a_section_a_newer_version_saved_picks_nothing() {
            const [win, settings] = opened("en");
            const v = fix("en", "none");
            v.readOnly = true;
            show(win, v);
            dead(settings, rowOf(win, v.translate.rows[0]), "a language");
        }

        function test_every_page_fits_and_names_its_controls_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        function test_every_page_fits_and_names_its_controls(data) {
            const [win] = opened(data.tag);
            const all = Fix.views[data.tag];
            for (const [name, v] of [["chosen", all.chosen]].concat(all.pages.map((p, i) => ["page " + i, p]))) {
                show(win, Kit.copy(v));
                compare(cut(win), [], name + ": no text cut");
                compare(spilled(win), [], name + ": rows clear of the footer, words inside them");
                compare(Kit.all(win.contentItem, o => heard(o) && !o.Accessible.name).length, 0, name + ": every control named");
            }
        }

        function test_a_full_page_of_the_most_rows_fits_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // With `[ui] page_rows` at its top, a page holds only the languages that fit under the band at a slot's least
        // height, as the hub pages them (P15), so no row shrinks its words.
        function test_a_full_page_of_the_most_rows_fits(data) {
            const [win] = opened(data.tag, undefined, Lists.rows);
            const v = fix(data.tag, "chosen");
            const [pg, gap] = [win.sh.page, win.sh.lists.row_px[1]];
            tryVerify(() => win.page.room > 0, 2000, "laid out");
            const fit = Math.floor((win.page.room - win.sh.langs.band_px[0]) / (pg.slot_least_px + gap));
            verify(fit < Lists.rows, "fewer than page_rows fit: " + fit);
            const rs = Fix.views[data.tag].pages.reduce((all, p) => all.concat(p.translate.rows), []);
            v.translate.rows = rs.slice(0, fit);
            show(win, v);
            compare(rows(win).length, fit);
            compare(rows(win).filter(r => r.height < pg.slot_least_px - pg.fit_px).length, 0, "rows at a slot's least");
            compare(cut(win), [], "no text cut");
            compare(spilled(win), [], "rows clear of the footer, words inside them");
        }

        // Edge 14: the words read from the right in place, and nothing mirrors.
        function test_arabic_flips_text_only() {
            // The first row's code chip, where it is drawn in `win` showing view `v`.
            const code = (win, v) => {
                const r = v.translate.rows[0];
                return Kit.box(win, Kit.texts(rowOf(win, r), r.badge)[0].parent).x;
            };
            const [en] = opened("en");
            const e = fix("en", "chosen");
            show(en, e);
            const [win] = opened("ar");
            const v = fix("ar", "chosen");
            show(win, v);
            verify(!win.contentItem.LayoutMirroring.enabled, "no mirroring");
            compare(code(win, v), code(en, e), "the code keeps its place");
            const row = rowOf(win, v.translate.rows[0]);
            compare(Kit.texts(row, v.translate.rows[0].own)[0].horizontalAlignment, Text.AlignRight, "from the right");
            compare(Kit.texts(band(win), v.translate.band.title)[0].horizontalAlignment, Text.AlignRight);
            const xs = caps(win).map(k => Kit.box(win, k).x);
            verify(xs.every((x, i) => i === 0 || x > xs[i - 1]), "the strip stays left to right");
        }

        // Edge 15: high contrast draws the chosen row, the code, the tag and the tip in the system's colours.
        function test_high_contrast_takes_the_system_colours() {
            const [win] = opened("en", Hc.lk);
            const p = Hc.lk.palette;
            const v = fix("en", "chosen");
            show(win, v);
            const on = rowOf(win, v.translate.rows.find(r => r.on));
            verify(Qt.colorEqual(on.fill, p.pop_sel), "the chosen row, in Highlight");
            verify(Qt.colorEqual(on.ink, Hc.lk.sel_ink), "its words, in HighlightText");
            const tagged = rowOf(win, v.translate.rows.find(r => !!r.yours));
            const tag = Kit.texts(tagged, v.translate.rows.find(r => !!r.yours).yours)[0];
            verify(Qt.colorEqual(tag.color, Hc.lk.sel_ink) && Qt.colorEqual(tag.parent.color, p.pop_hover), "the tag");
            const code = Kit.texts(on, v.translate.rows.find(r => r.on).badge)[0];
            verify(Qt.colorEqual(code.color, p.legend) && Qt.colorEqual(code.parent.color, p.chip_bg), "the code");
            const tip = band(win).tip;
            verify(Qt.colorEqual(tip.color, p.pop_ink), "the tip");
            const said = Kit.texts(tip, v.translate.band.caps.find(c => !!c.badge).tip)[0];
            verify(Qt.colorEqual(said.color, p.pop_bg), "the tip's words");
        }

        function test_the_bands_words_and_strip_stay_inside_it_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // The band keeps its height, and its title, hint and plate stay inside it.
        function test_the_bands_words_and_strip_stay_inside_it(data) {
            const [win] = opened(data.tag);
            const v = fix(data.tag, "chosen");
            show(win, v);
            const b = band(win);
            compare(b.height, b.g.band_px[0], "the band's own height");
            const tol = win.sh.page.fit_px;
            const outside = o => {
                const [a, z] = [o.mapToItem(b, 0, 0), o.mapToItem(b, o.width, o.height)];
                return a.x < -tol || a.y < -tol || z.x > b.width + tol || z.y > b.height + tol;
            };
            const said = [v.translate.band.title, v.translate.band.hint].map(t => Kit.texts(b, t)[0]);
            compare(said.filter(outside).map(o => o.text), [], "the words");
            verify(!outside(caps(win)[0].parent.parent), "the strip's plate");
        }
    }
}
