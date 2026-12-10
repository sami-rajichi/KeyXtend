// Apps that need real key presses, Email endings and Features on or off over a stand-in Settings object (P13): apps
// tick then add, Add (n) dims with no ticks and the list names a pick it left out, Remove asks for its row, an ending
// typed is checked live and Add dims until it passes, a feature that waits shows why and Try again, none acts on a
// section a newer version saved, no text is cut in any language and list rows stay clear of the footer with their words
// inside them, Arabic flips text only while the typed line stays left to right, and high contrast takes the system's
// colours.
import QtQuick
import QtTest
import "../qml"
import "fixtures/settingslists.js" as Fix
import "clipkit.js" as Clip
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light-contrast.js" as Hc

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_lists"
        host: root

        // View `name` in language `tag`, a copy, each open app's own icon drawn as the kit's picture.
        function fix(tag, name) {
            const v = Kit.copy(Fix.views[tag][name]);
            for (const r of v.apps ? v.apps.rows : [])
                r.icon = r.icon ? Clip.picture : null;
            return v;
        }
        // The footer's action that sends `act` in view `v`, drawn.
        function act(win, v, kind) {
            return control(win, v.acts.find(a => a.act === kind).name, Accessible.Button);
        }
        // The drawn row whose readers' group or box is named `name`.
        function rowNamed(win, name) {
            const hits = Kit.all(win.page, o => o.visible && o.item !== undefined && o.Accessible.name === name);
            compare(hits.length, 1, name);
            return hits[0];
        }
        // The typed line's field.
        function field(win) {
            return Kit.all(win.page, o => o.visible && o.Accessible.role === Accessible.EditableText)[0];
        }
        // The footer's top edge in `win`.
        function footTop(win) {
            return Kit.box(win, Kit.all(win.page, o => o.pager !== undefined && o.lead !== undefined)[0]).y;
        }
        // The drawn list rows and the texts over them in `win` that run past the footer's top.
        function underFoot(win, v) {
            const top = footTop(win) + win.sh.page.fit_px;
            const part = v.apps || v.endings;
            const rows = Kit.all(win.page, o => o.visible && o.item === true);
            const said = [part.line].concat(part.empty ? [part.empty] : []);
            const lines = said.reduce((all, t) => all.concat(Kit.texts(win.page, t)), []);
            return rows.concat(lines).filter(o => { const b = Kit.box(win, o); return b.y + b.h > top; });
        }
        // The texts in the drawn list rows of `win` that run above or below their row, as drawn.
        function spilled(win) {
            const tol = win.sh.page.fit_px;
            const out = (r, o) => o.mapToItem(r, 0, 0).y < -tol || o.mapToItem(r, 0, o.height).y > r.height + tol;
            const rows = Kit.all(win.page, o => o.visible && o.item === true);
            return rows.reduce((all, r) => all.concat(Kit.all(r, o => o.visible && o.font !== undefined && !!o.text && out(r, o))), []);
        }
        // View `name` in `tag` with `n` rows, each a copy of its first with its own id and name.
        function filled(tag, name, n) {
            const v = fix(tag, name);
            const part = v.apps || v.endings;
            const first = part.rows[0];
            part.rows = Array.from({ length: n }, (_, i) => Object.assign(Kit.copy(first), { id: first.id + i, name: first.name + i, label: first.label + i }));
            return v;
        }

        function test_the_sub_pages_are_named_as_the_hub_names_them() {
            for (const [name, id] of [["apps", "apps"], ["endings", "endings"], ["features", "features"]])
                compare(fix("en", name).sub.id, names.subs[id], name);
        }

        function test_each_listed_app_has_remove_and_add_opens_the_apps_open_now() {
            const [win, settings] = opened("en");
            const v = fix("en", "apps");
            show(win, v);
            compare(Kit.texts(win.page, v.apps.line).length, 1, "the line");
            for (const r of v.apps.rows) {
                mouseClick(control(win, r.label, Accessible.Button));
                compare(Kit.last(settings), Kit.said(names.acts.remove, "", r.id, 0), r.id);
            }
            mouseClick(act(win, v, names.acts.add));
            compare(Kit.last(settings), Kit.said(names.acts.add, "", "", 0));
        }

        function test_apps_tick_then_add_and_add_n_dims_with_no_ticks() {
            const [win, settings] = opened("en");
            const v = fix("en", "adding");
            show(win, v);
            compare(Kit.texts(win.page, v.sub.name).length, 1, "the crumb");
            dead(settings, act(win, v, names.acts.add), "Add (0)");
            const had = v.apps.rows.find(r => r.listed);
            const box = control(win, had.label, Accessible.CheckBox);
            compare(Kit.texts(box, had.sub).length, 1, "it says it is added");
            dead(settings, box, "an app listed already");
            const open = v.apps.rows.find(r => !r.listed && !r.ticked);
            mouseClick(control(win, open.label, Accessible.CheckBox));
            compare(Kit.last(settings), Kit.said(names.acts.app, "", open.id, 0));
            const t = fix("en", "ticked");
            show(win, t);
            const ticked = t.apps.rows.find(r => r.ticked);
            verify(control(win, ticked.label, Accessible.CheckBox).Accessible.checked, "ticked");
            mouseClick(act(win, t, names.acts.add));
            compare(Kit.last(settings), Kit.said(names.acts.add, "", "", 0));
            const left = fix("en", "left");
            show(win, left);
            compare(Kit.texts(win.page, left.note).length, 1, "the list names the pick Add (n) left out");
        }

        function test_an_open_app_shows_its_own_icon() {
            const [win] = opened("en");
            const v = fix("en", "adding");
            show(win, v);
            const pics = Kit.all(win.page, o => o.visible && o.status !== undefined && String(o.source) === Clip.picture);
            compare(pics.length, v.apps.rows.filter(r => !!r.icon).length);
            verify(pics.length > 0, "the fixture has one");
        }

        function test_remove_asks_for_its_ending_and_add_dims_at_the_limit() {
            const [win, settings] = opened("en");
            const v = fix("en", "endings");
            show(win, v);
            compare(Kit.texts(win.page, v.note).length, 1, "the count note");
            compare(Kit.texts(win.page, v.endings.line).length, 1, "the row's hint");
            const first = v.endings.rows[0];
            mouseClick(control(win, first.label, Accessible.Button));
            compare(Kit.last(settings), Kit.said(names.acts.remove, "", first.name, 0));
            mouseClick(act(win, v, names.acts.add));
            compare(Kit.last(settings), Kit.said(names.acts.add, "", "", 0));
            v.acts[0].on = false;
            show(win, Kit.copy(v));
            dead(settings, act(win, v, names.acts.add), "Add at the limit");
        }

        function test_an_ending_typed_is_checked_live_and_add_dims_until_it_passes() {
            const [win, settings] = opened("en");
            const v = fix("en", "typed");
            show(win, v);
            const f = field(win);
            verify(f.focus, "the field takes the focus");
            compare(Kit.texts(win.page, v.endings.typed.at).length, 1, "the @");
            dead(settings, act(win, v, names.acts.add), "Add with nothing typed");
            f.insert(f.length, "p");
            compare(Kit.last(settings), Kit.said(names.acts.type, "", "p", 0), "each change goes to the hub");
            for (const name of ["bad", "listed"]) {
                const b = fix("en", name);
                show(win, b);
                compare(f.text, b.endings.typed.text, name + ": the field shows the hub's text");
                compare(Kit.texts(win.page, b.endings.typed.check).length, 1, name);
                dead(settings, act(win, b, names.acts.add), "Add when " + name);
            }
            const ok = fix("en", "ok");
            show(win, ok);
            compare(Kit.texts(win.page, ok.endings.typed.check).length, 1, "it passes");
            mouseClick(act(win, ok, names.acts.add));
            compare(Kit.last(settings), Kit.said(names.acts.add, "", "", 0));
            mouseClick(act(win, ok, names.acts.back));
            compare(Kit.last(settings), Kit.said(names.acts.back, "", "", 0), "Cancel");
        }

        // A window made again shows the hub's text in the field: a one-line field, which takes no Tab or line break.
        function test_a_window_made_again_shows_what_add_would_add() {
            const [win, settings] = opened("en");
            const ok = fix("en", "ok");
            show(win, ok);
            const f = field(win);
            compare(f.text, ok.endings.typed.text, "what Add would add");
            compare(f.echoMode, TextInput.Normal, "a one-line field");
            compare(settings.calls.filter(c => c.startsWith(names.acts.type + " ")).length, 0, "showing it sends nothing");
        }

        function test_a_feature_that_waits_shows_why_and_try_again() {
            const [win, settings] = opened("en");
            const v = fix("en", "features");
            show(win, v);
            const waits = v.features.find(r => r.retry && r.switch);
            const row = rowNamed(win, waits.name);
            compare(Kit.texts(row, waits.note).length, 1, "why it waits");
            const again = Kit.all(row, o => heard(o, Accessible.Button) && o.Accessible.name === v.names.retry);
            compare(again.length, 1, "Try again");
            mouseClick(again[0]);
            compare(Kit.last(settings), Kit.said(names.acts.retry, waits.id, "", 0));
            const blocked = v.features.find(r => !r.switch && !r.retry);
            compare(Kit.texts(rowNamed(win, blocked.name), blocked.note).length, 1, "edge 16: why it cannot start");
            const on = v.features.find(r => r.on && !r.note);
            const card = rowNamed(win, on.name);
            compare(Kit.texts(card, on.hint).length, 1, "its hint");
            const flip = Kit.all(card, o => heard(o, Accessible.Button) && o.Accessible.name === on.name);
            compare(flip.length, 1, "its switch");
            mouseClick(flip[0]);
            compare(Kit.last(settings), Kit.said(names.acts.feature, on.id, "", 0));
            Object.assign(waits, { starting: true, retry: false, note: Fix.views.en.starting });
            show(win, Kit.copy(v));
            const now = rowNamed(win, waits.name);
            compare(Kit.texts(now, waits.note).length, 1, "what is starting");
            compare(Kit.all(now, o => heard(o, Accessible.Button) && o.Accessible.name === v.names.retry).length, 0);
        }

        // Plan edge 4: on a section a newer version saved, no switch or Try again acts.
        function test_a_section_a_newer_version_saved_switches_nothing() {
            const [win, settings] = opened("en");
            const v = fix("en", "features");
            v.readOnly = true;
            show(win, v);
            const waits = v.features.find(r => r.retry && r.switch);
            const row = rowNamed(win, waits.name);
            const again = Kit.all(row, o => heard(o, Accessible.Button) && o.Accessible.name === v.names.retry)[0];
            dead(settings, again, "Try again");
            const on = v.features.find(r => r.on && !r.note);
            const card = rowNamed(win, on.name);
            dead(settings, Kit.all(card, o => heard(o, Accessible.Button) && o.Accessible.name === on.name)[0], "its switch");
        }

        function test_every_list_fits_and_names_its_controls_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // No text is cut, drawn past its box or out of the window, and every control has a name.
        function test_every_list_fits_and_names_its_controls(data) {
            const [win] = opened(data.tag);
            const tol = win.sh.page.fit_px;
            for (const name of Object.keys(Fix.views[data.tag]).filter(n => typeof Fix.views[data.tag][n] === "object")) {
                show(win, fix(data.tag, name));
                const said = Kit.all(win.contentItem, o => o.visible && o.font !== undefined && !!o.text);
                compare(said.filter(o => o.truncated).map(o => o.text), [], name + ": no text elided");
                compare(said.filter(o => o.contentWidth > o.width + tol).map(o => o.text), [], name + ": within its width");
                const out = said.filter(o => {
                    const b = Kit.box(win, o);
                    return b.x < -tol || b.y < -tol || b.x + b.w > win.width + tol || b.y + b.h > win.height + tol;
                });
                compare(out.map(o => o.text), [], name + ": inside the window");
                const shown = Kit.all(win.contentItem, o => heard(o));
                compare(shown.filter(o => !o.Accessible.name).length, 0, name + ": every control named");
                const v = Fix.views[data.tag][name];
                if (v.apps || v.endings)
                    compare(underFoot(win, v).length, 0, name + ": clear of the footer");
                compare(spilled(win).map(o => o.text), [], name + ": the words inside their rows");
            }
        }

        function test_a_full_page_of_the_most_rows_keeps_its_words_in_rows_clear_of_the_footer_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // M1: with `[ui] page_rows` at its top, list rows shrink to share the room, as the page's rows do, and a row's
        // two lines shrink with it.
        function test_a_full_page_of_the_most_rows_keeps_its_words_in_rows_clear_of_the_footer(data) {
            const [win] = opened(data.tag, undefined, Fix.rows);
            for (const name of ["apps", "adding", "endings"]) {
                const v = filled(data.tag, name, Fix.rows);
                show(win, v);
                compare(underFoot(win, v).map(o => o.text || o.Accessible.name), [], name + ": clear of the footer");
                compare(spilled(win).map(o => o.text), [], name + ": the words inside their rows");
            }
        }

        // Edge 14: texts read from the right in place, nothing mirrors, and the typed line stays left to right.
        function test_arabic_flips_text_only_and_the_typed_line_stays_left_to_right() {
            const [en] = opened("en");
            show(en, fix("en", "endings"));
            const end = (win, o) => Kit.box(win, o).x + o.width;
            const right = end(en, control(en, fix("en", "endings").endings.rows[0].label, Accessible.Button));
            const [win] = opened("ar");
            const v = fix("ar", "endings");
            show(win, v);
            verify(!win.contentItem.LayoutMirroring.enabled, "no mirroring");
            compare(end(win, control(win, v.endings.rows[0].label, Accessible.Button)), right, "Remove keeps its place");
            compare(Kit.texts(win.page, v.endings.line)[0].horizontalAlignment, Text.AlignRight, "Arabic reads from the right");
            const t = fix("ar", "ok");
            show(win, t);
            const f = field(win);
            const at = Kit.texts(win.page, t.endings.typed.at)[0];
            verify(Kit.box(win, at).x < Kit.box(win, f).x, "the @ comes first");
            compare(f.horizontalAlignment, TextInput.AlignLeft, "the field reads left to right");
        }

        // Edge 15: high contrast draws the status band, a ticked row and the tile's icon in the system's colours.
        function test_high_contrast_takes_the_system_colours() {
            const [win] = opened("en", Hc.lk);
            const p = Hc.lk.palette;
            const v = fix("en", "features");
            show(win, v);
            const band = Kit.all(win.page, o => o.visible && o.stat === true)[0];
            verify(Qt.colorEqual(band.color, p.warn), "the band, in the warning's colour");
            verify(Qt.colorEqual(band.ink, Hc.lk.sel_ink), "its words, in the selection's ink");
            show(win, fix("en", "ticked"));
            const picked = Kit.all(win.page, o => o.visible && o.item !== undefined && o.ticked)[0];
            verify(Qt.colorEqual(picked.fill, p.pop_sel), "a ticked row, in Highlight");
        }
    }
}
