// The Settings page's row parts over a stand-in Settings object (P13): each of the hub's kinds clicks to its act, ends
// and ties dim, Custom shows, a row not live says why, readers hear each row, the pager stays centred, every page fits
// in EN, FR and AR, and Arabic flips text only.
import QtQuick
import QtTest
import "fixtures/settings.js" as Fix
import "fixtures/ui-en.js" as En
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_rows"
        host: root

        // The rows know each kind and style the hub writes, and no other.
        function test_the_kinds_and_styles_are_the_hubs() {
            const views = [].concat(...Kit.langs.map(t => Kit.every(t)));
            const rows = [].concat(...views.map(v => v.rows));
            const seen = pick => [...new Set(rows.map(pick).filter(s => !!s))].sort();
            compare(seen(r => r.kind), Object.values(names.kinds).sort());
            compare(seen(r => r.style), Object.values(names.styles).sort());
        }

        function test_each_kind_clicks_its_act() {
            const [win, settings] = opened("en");
            const a = Fix.acts;
            const click = (key, advanced, name, role, kind, arg) => {
                const v = Kit.showing("en", key, advanced);
                verify(v, key);
                show(win, v);
                const r = Kit.row(v, key);
                mouseClick(control(win, name(r), role));
                compare(Kit.last(settings), Kit.said(kind, r.owner, r.key, arg), key);
            };
            click("sound_key", false, r => r.label, Accessible.Button, a.flip, 0);
            click("sound_volume", false, r => r.steps.plus, Accessible.Button, a.step, 1);
            click("sound_volume", false, r => r.steps.minus, Accessible.Button, a.step, -1);
            click("join_rule", true, r => r.steps.plus, Accessible.Button, a.step, 1);
            click("mode", false, r => r.choices[0].label, Accessible.RadioButton, a.pick, 0);
            click("check_days", true, r => r.choices[1].label, Accessible.CheckBox, a.tick, 1);
            click("keys", false, r => r.choices[2].label, Accessible.CheckBox, a.toggle, 2);
            click("shortcut_pages", false, r => r.label, Accessible.Button, a.open, 0);
            click("key_apps", true, r => r.label, Accessible.Button, a.open, 0);
            click("reset_size", false, r => r.label, Accessible.Button, a.press, 0);
        }

        function test_advanced_back_and_the_pager_ask_the_hub() {
            const [win, settings] = opened("en");
            const a = Fix.acts;
            const [one, two] = Kit.paged("en");
            show(win, one);
            dead(settings, control(win, one.names.previous), "Back a page on the first page");
            mouseClick(control(win, one.names.next));
            compare(Kit.last(settings), Kit.said(a.page, "", "", 1));
            show(win, two);
            mouseClick(control(win, two.names.previous));
            compare(Kit.last(settings), Kit.said(a.page, "", "", -1));
            const main = Kit.showing("en", "size", false);
            show(win, main);
            mouseClick(control(win, main.names.advanced));
            compare(Kit.last(settings), Kit.said(a.advanced, "", "", 0));
            const adv = Kit.showing("en", "key_apps", true);
            show(win, adv);
            verify(Kit.texts(win.page, adv.names.advanced).length === 1, "the heading names the Advanced page");
            mouseClick(control(win, adv.names.back));
            compare(Kit.last(settings), Kit.said(a.back, "", "", 0));
        }

        // Edge 1: a step past an end dims and does nothing; a tie's dimmed step names the tied row on the row.
        function test_minus_and_plus_dim_at_an_end_and_a_tie_names_its_row() {
            const [win, settings] = opened("en");
            const ends = Kit.caseView("en", "ends");
            show(win, ends);
            const [slow, fast] = [Kit.row(ends, "slow"), Kit.row(ends, "fast")];
            verify(slow.steps.low && fast.steps.high && !slow.steps.tie);
            dead(settings, control(win, slow.steps.minus), "minus at the lowest");
            dead(settings, control(win, fast.steps.plus), "plus at the highest");
            verify(control(win, slow.steps.plus).enabled, "plus away from the end");
            compare(Kit.texts(win.page, slow.hint).length, 1, "an end of its own keeps the hint");
            const tie = Kit.caseView("en", "tie");
            show(win, tie);
            const [low, high] = [Kit.row(tie, "slow"), Kit.row(tie, "fast")];
            verify(low.steps.tie && high.steps.tie);
            dead(settings, control(win, low.steps.plus), "plus the tie stops");
            dead(settings, control(win, high.steps.minus), "minus the tie stops");
            compare(Kit.texts(win.page, low.steps.tie).length, 1, low.steps.tie);
            compare(Kit.texts(win.page, high.steps.tie).length, 1, high.steps.tie);
        }

        // Edge 3: a value no choice matches shows Custom, between chevrons and on segments, and nothing writes it.
        function test_custom_shows_and_is_kept() {
            const [win, settings] = opened("en");
            for (const [name, key] of [["custom", "history_join"], ["segments", "log_level"]]) {
                const v = Kit.caseView("en", name);
                show(win, v);
                const r = Kit.row(v, key);
                verify(r.custom, key);
                compare(Kit.texts(win.page, r.value).length, 1, key + " shows " + r.value);
                for (const c of r.choices.filter(c => r.style === names.styles.segments))
                    verify(!control(win, c.label, Accessible.RadioButton).Accessible.checked, c.label);
            }
            compare(settings.calls.filter(c => c.startsWith(Fix.acts.pick) || c.startsWith(Fix.acts.step)), []);
        }

        // A row not live dims, does nothing, and names the switch that turns it on in its hint's place.
        function test_a_row_not_live_dims_and_says_why() {
            const [win, settings] = opened("en");
            const v = Kit.caseView("en", "off");
            show(win, v);
            const [on, learn, chips, domains] = ["on", "learn", "chips", "domains"].map(k => Kit.row(v, k));
            verify(on.live && !learn.live && !chips.live && !domains.live);
            verify(control(win, on.label).enabled, "its switch stays live");
            dead(settings, control(win, learn.label), "a switch not live");
            dead(settings, control(win, chips.steps.plus), "a stepper not live");
            dead(settings, control(win, domains.label), "a list not live");
            verify(!!learn.reason && learn.reason !== learn.hint, "the hub says why");
            compare(Kit.texts(win.page, learn.hint).length, 0, "the reason takes the hint's place");
            const why = Kit.texts(win.page, learn.reason);
            verify(why.length >= 1, "its reason shows");
            why.forEach(w => verify(Qt.colorEqual(w.color, win.lk.off_ink), "faded as far as it still reads"));
            verify(Qt.colorEqual(Kit.texts(win.page, on.hint)[0].color, win.lk.palette.pop_muted), "a live row's hint");
        }

        // Edge 4: a newer section's rows read only, and the footer says why.
        function test_a_newer_section_reads_only_with_its_note() {
            const [win, settings] = opened("en");
            const v = Kit.caseView("en", "newer");
            show(win, v);
            verify(v.readOnly);
            for (const r of v.rows) {
                const said = r.kind === names.kinds.number ? [r.steps.minus, r.steps.plus] : [r.label];
                said.forEach(n => dead(settings, control(win, n), r.key));
            }
            compare(Kit.texts(win.page, v.note).length, 1, v.note);
        }

        // Each row is a named group with its hint, note or reason heard, as is each set of choices; a
        // stepper's well is named after its row.
        function test_readers_hear_each_row_its_note_and_its_set() {
            const [win] = opened("en");
            const v = Kit.showing("en", "mode", false);
            show(win, v);
            const r = Kit.row(v, "mode");
            const g = rowOf(win, r);
            compare([g.Accessible.role, g.Accessible.name, g.Accessible.description], [Accessible.Grouping, r.label, r.hint]);
            const sets = Kit.all(g, o => o !== g && heard(o, Accessible.Grouping));
            compare(sets.map(s => s.Accessible.name), [r.label], "the segments' group");
            compare(Kit.all(sets[0], o => heard(o, Accessible.RadioButton)).length, r.choices.length);
            const n = Kit.showing("en", "sound_volume", false);
            show(win, n);
            const s = Kit.row(n, "sound_volume");
            const well = Kit.all(rowOf(win, s), o => heard(o, Accessible.StaticText) && o.Accessible.name === s.label);
            compare(well.map(w => w.Accessible.description), [s.value], "the well, named after its row");
            const tie = Kit.caseView("en", "tie");
            show(win, tie);
            const low = Kit.row(tie, "slow");
            compare(rowOf(win, low).Accessible.description, low.steps.tie, "a tie's note is heard");
            const off = Kit.caseView("en", "off");
            show(win, off);
            const learn = Kit.row(off, "learn");
            compare(rowOf(win, learn).Accessible.description, learn.reason, "a reason is heard");
            const p = Kit.showing("en", "shortcut_pages", false);
            show(win, p);
            const pr = Kit.row(p, "shortcut_pages");
            compare(control(win, pr.label, Accessible.Button).Accessible.description, pr.hint, "a whole row");
        }

        function test_the_pager_sits_centred_and_stays_put_and_a_short_page_keeps_the_footer() {
            const [win] = opened("en");
            const [one, two] = Kit.paged("en");
            const slack = win.sh.page.centre_px;
            const span = v => {
                const [back, on] = [control(win, v.names.previous), control(win, v.names.next)];
                return [back.mapToItem(win.page, 0, 0).x, on.mapToItem(win.page, on.width, 0).x];
            };
            show(win, one);
            const first = span(one);
            fuzzyCompare((first[0] + first[1]) / 2, win.page.width / 2, slack);
            show(win, two);
            fuzzyCompare(span(two)[0], first[0], slack);
            const short = Kit.showing("en", "lang_key", false);
            const full = Kit.showing("en", "slow", false);
            verify(short.rows.length === 1 && full.rows.length === En.settings.pageRows);
            show(win, short);
            const y = Kit.texts(win.page, short.note)[0].mapToItem(win.page, 0, 0).y;
            show(win, full);
            fuzzyCompare(Kit.texts(win.page, full.note)[0].mapToItem(win.page, 0, 0).y, y, slack);
        }

        function test_every_page_fits_and_names_its_controls_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // At the window's one size, so its narrowest, no text is cut, drawn past its box or out of the window, a row's
        // words stay in its card, and every control has a name; the note a key leaves fits too, also beside the pager.
        // Each row takes the slots that its words need, so a wider font may show a page of the fixture as two.
        function test_every_page_fits_and_names_its_controls(data) {
            const [win] = opened(data.tag);
            const tol = win.sh.page.fit_px;
            compare([win.width, win.height], win.sh.size_px, "the window's one size");
            const split = v => Kit.split(win, v, win.page.rows);
            const paged = v => split(v).map(p => Object.assign(p, { page: v.page, pages: v.pages }));
            for (const v of [].concat(...Kit.every(data.tag).map(paged))) {
                show(win, v);
                const at = v.title + " " + v.pageText + (v.advanced ? " advanced" : "");
                fits(win, at);
                const rows = Kit.all(win.page, o => o.visible && o.words !== undefined && !!o.row);
                compare(rows.filter(o => o.words.height > o.height + tol).map(o => o.row.key), [], at + ": words inside the row");
                const shown = Kit.all(win.contentItem, o => heard(o));
                verify(shown.length > 0, at);
                compare(shown.filter(o => !o.Accessible.name).length, 0, at + ": every control named");
                // A newer version's note keeps its place after a key; any other page shows the click-only note.
                win.keys.shown = true;
                verify(waitForPolish(win), "laid out");
                compare(Kit.texts(win.page, v.readOnly ? v.note : v.clickOnly).length, 1, at + ": the note after a key");
                fits(win, at + " after a key");
                win.keys.shown = false;
            }
        }

        function test_a_long_note_gives_way_before_its_words_are_cut_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // As the note after a key grows beside the pager, as a wider font sets it (P15), its icon gives its room before
        // a word of it is cut.
        function test_a_long_note_gives_way_before_its_words_are_cut(data) {
            const [win] = opened(data.tag);
            const [v] = Kit.paged(data.tag);
            const words = v.clickOnly.split(" ");
            const short = words.reduce((a, w) => w.length < a.length ? w : a);
            for (let more = "", marked = true; marked; more += " " + short) {
                const long = Kit.copy(v);
                long.clickOnly += more;
                show(win, long);
                win.keys.shown = true;
                verify(waitForPolish(win), "laid out");
                const note = Kit.texts(win.page, long.clickOnly);
                compare(note.length, 1, "the note shows");
                verify(!note[0].truncated, "whole: " + long.clickOnly);
                marked = Kit.all(note[0].parent, o => o.visible && o.icon !== undefined).length > 0;
            }
        }

        function test_a_rows_hint_takes_the_lines_its_slot_holds_data() {
            return ["en", "fr"].map(t => ({ tag: t }));
        }
        // As a hint beside the widest choice grows, as a wider font sets it (P15), it takes a line more in its slot before a
        // word of it is cut; Arabic's taller lines fill the slot at two.
        function test_a_rows_hint_takes_the_lines_its_slot_holds(data) {
            const [win] = opened(data.tag);
            for (let n = 0, lines = 0; lines <= win.sh.page.hint_lines; n++) {
                const v = Kit.showing(data.tag, "log_level", true);
                const r = Kit.row(v, "log_level");
                r.hint += " ·".repeat(n);
                show(win, v);
                const hint = Kit.texts(win.page, r.hint);
                compare(hint.length, 1, "the hint shows");
                verify(!hint[0].truncated, "whole: " + r.hint);
                const row = rowOf(win, r);
                verify(row.words.height <= row.height + win.sh.page.fit_px, "the words in the row");
                lines = hint[0].lineCount;
            }
        }

        // Edge 14: texts read right to left in place; numbers stay Western; no control moves; the heading starts after
        // its tile and reads its parts from the right.
        function test_arabic_flips_text_only() {
            const [win] = opened("ar");
            const [one] = Kit.paged("ar");
            const pg = win.sh.page;
            show(win, one);
            verify(!win.contentItem.LayoutMirroring.enabled);
            verify(/^[0-9]+ من [0-9]+$/.test(one.pageText), one.pageText);
            compare(Kit.texts(win.page, one.pageText).length, 1);
            const [back, on] = [control(win, one.names.previous), control(win, one.names.next)];
            verify(back.mapToItem(null, 0, 0).x < on.mapToItem(null, 0, 0).x, "Back a page on the left");
            const r = one.rows.find(r => r.kind === names.kinds.number);
            const [minus, plus] = [control(win, r.steps.minus), control(win, r.steps.plus)];
            verify(minus.mapToItem(null, 0, 0).x < plus.mapToItem(null, 0, 0).x, "minus on the left");
            verify(minus.mapToItem(win.page, 0, 0).x > win.page.width / 2, "the control on the right");
            compare(Kit.texts(win.page, r.label)[0].horizontalAlignment, Text.AlignRight);
            const x = (o) => o.mapToItem(win.page, 0, 0).x;
            const title = Kit.texts(win.page, one.title)[0];
            fuzzyCompare(x(title), pg.tile_px[0] + pg.head_px[2], pg.fit_px, "the name sits next to the tile");
            const adv = Kit.showing("ar", "key_apps", true);
            show(win, adv);
            const b = control(win, adv.names.back);
            const crumb = Kit.texts(win.page, adv.names.advanced)[0];
            fuzzyCompare(x(crumb), x(b) + b.width + 2 * pg.head_px[2] + pg.tile_px[0], pg.fit_px, "the crumb comes first");
            verify(x(Kit.texts(win.page, adv.title)[0]) > x(crumb), "the name reads from the right");
        }
    }
}
