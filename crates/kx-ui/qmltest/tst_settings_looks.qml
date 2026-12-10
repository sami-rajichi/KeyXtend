// The Settings window in each theme's own look (P13, design/settings-parts.css): Native's sunken selector, each theme's
// switch, the rail's lit section and its 13 icons, and high contrast in the system colours only.
import QtQuick
import QtTest
import "fixtures/settings.js" as Fix
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-light-contrast.js" as Hc
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_looks"
        host: root

        // The keycaps of choice row `key` of view `v`: a lit one, then an unlit one, or null where there is none.
        function caps(win, v, key, role) {
            const r = Kit.row(v, key);
            const pick = on => r.choices.find(c => c.on === on);
            return [pick(true), pick(false)].map(c => c ? control(win, c.label, role) : null);
        }
        // The group of choices inside the drawn row of row view `r`.
        function setOf(win, r) {
            const g = rowOf(win, r);
            const sets = Kit.all(g, o => o !== g && heard(o, Accessible.Grouping));
            compare(sets.length, 1, r.key + "'s set");
            return sets[0];
        }
        // The word a keycap shows.
        function word(k) {
            return Kit.all(k, o => o.visible && o.font !== undefined && !!o.text)[0];
        }
        // A page in English with a live switch row that is on when `on`, and that row.
        function switching(on) {
            const v = Kit.every("en").find(v => v.rows.some(r => r.kind === names.kinds.switch && r.on === on && r.live && !r.readOnly));
            return [v, v.rows.find(r => r.kind === names.kinds.switch && r.on === on && r.live)];
        }

        // The shown shadow layers under `o`.
        function shades(o) {
            return Kit.all(o, s => s.visible && s.shadow !== undefined).map(s => s.shadow);
        }

        // Native's segments and chips sit in a sunken group: clear at rest, the chosen one in the card's colour with its
        // line and lift, bold, and the ring's bar under it (.seg, .kc.on, .kc.on::after).
        function test_native_segments_sit_in_a_sunken_selector() {
            const [win] = opened("en", N.lk);
            const [p, c] = [N.lk.palette, win.sh.controls];
            const v = Kit.showing("en", "mode", false);
            show(win, v);
            const set = setOf(win, Kit.row(v, "mode"));
            const [lit, other] = caps(win, v, "mode", Accessible.RadioButton);
            verify(Qt.colorEqual(set.color, p.chip_bg), "the sunken group");
            compare(set.radius, N.lk.look.key_radius_px + c.selector_px[2]);
            verify(lit.sunk && other.sunk);
            compare(other.face.color.a, 0, "clear at rest");
            verify(Qt.colorEqual(word(other).color, p.pop_ink));
            verify(Qt.colorEqual(lit.face.color, p.pop_bg), "the card's colour");
            verify(Qt.colorEqual(lit.face.border.color, p.pop_line));
            compare(shades(lit), N.lk.look.settings.lift, "the lit one lifts");
            compare(shades(other), [], "the others sit flat");
            compare(word(lit).font.weight, c.selector_weight);
            verify(lit.bar.visible && !other.bar.visible);
            verify(Qt.colorEqual(lit.bar.color, p.ring), "the ring's bar");
            compare([lit.bar.width, lit.bar.height], [c.selector_px[3], c.selector_px[4]]);
            const adv = Kit.showing("en", "check_days", true);
            show(win, adv);
            verify(caps(win, adv, "check_days", Accessible.CheckBox)[0].sunk, "chips too");
            const keys = Kit.showing("en", "keys", false);
            show(win, keys);
            verify(!caps(win, keys, "keys", Accessible.CheckBox)[0].sunk, "the strip's keys stay keycaps");
        }

        function test_et66_and_dolch_segments_are_lit_keycaps_data() {
            return [{ tag: "et66", lk: E.lk }, { tag: "dolch", lk: D.lk }];
        }
        function test_et66_and_dolch_segments_are_lit_keycaps(data) {
            const [win] = opened("en", data.lk);
            const v = Kit.showing("en", "mode", false);
            show(win, v);
            const [lit, other] = caps(win, v, "mode", Accessible.RadioButton);
            verify(!lit.sunk && !other.sunk);
            verify(Qt.colorEqual(word(lit).color, data.lk.palette.on_ink));
        }

        // Dolch's switch `t`: its well's inset layers, its knob's shadows and its knob's drawn edges.
        function well(t) {
            const knob = edges(t.knob, D.lk.palette.legend, D.lk.shape.line.px);
            return [Kit.all(t, o => o.layers !== undefined)[0].layers, shades(t.knob), knob];
        }
        // The drawn edges under `o`: clear boxes with a border `px` wide in `ink`.
        function edges(o, ink, px) {
            return Kit.all(o, e => e.visible && e.border !== undefined && e.color.a === 0 && e.border.width === px && Qt.colorEqual(e.border.color, ink));
        }

        // Fluent's pill on Native, ET66's latching keycap with its light, Dolch's square cap sliding in an inset well,
        // edged so it reads at 3:1 (.trk, .kn).
        function test_each_theme_draws_its_switch() {
            const [on, off] = [switching(true), switching(false)];
            const sw = (win, [v, r]) => {
                show(win, v);
                return control(win, r.label, Accessible.Button);
            };
            const [nw] = opened("en", N.lk);
            compare(sw(nw, on).track.width, nw.sh.controls.track_px[0], "Native's pill");
            const [ew] = opened("en", E.lk);
            compare(sw(ew, on).track.width, ew.sh.controls.latch_px[0], "ET66's latch");
            const [dw] = opened("en", D.lk);
            const [pit, p] = [dw.sh.controls.pit_px, D.lk.palette];
            const lit = sw(dw, on).track;
            compare([lit.width, lit.height, lit.radius, lit.knob.width], [pit[0], pit[1], pit[2], pit[3]]);
            tryCompare(lit.knob, "x", pit[0] - pit[3] - pit[4]);
            verify(Qt.colorEqual(lit.color, p.on), "lit in the on colour");
            const [s, lits] = [D.lk.look.settings, well(lit)];
            compare(lits.slice(0, 2), [s.pit_on, s.knob], "the lit well's inset and the knob's shadow");
            compare(lits[2].length, 1, "one edge in the legend's ink");
            const dark = sw(dw, off).track;
            tryCompare(dark.knob, "x", pit[4]);
            verify(Qt.colorEqual(dark.color, D.lk.off_well), "the look's darker plate");
            compare(well(dark)[0], s.pit, "the dark well's inset");
        }

        // Native's lit section shows its icon and a bar in the ring's colour (.rk.on .i, .rk.on::after); the other themes
        // keep the lit ink and no bar; the page's tile takes the ring in every theme.
        function test_the_lit_section_takes_the_ring_on_native() {
            for (const [lk, native] of [[N.lk, true], [E.lk, false]]) {
                const [win] = opened("en", lk);
                const v = Fix.shown.en.view;
                show(win, v);
                const item = control(win, v.rail.find(r => r.on).name, Accessible.Button);
                const icon = Kit.all(item, o => o.icon !== undefined && o.tint !== undefined)[0];
                verify(Qt.colorEqual(icon.tint, native ? lk.palette.ring : lk.palette.pop_ink), "the lit icon");
                compare(item.bar.visible, native, "the accent bar");
                if (native)
                    compare([item.bar.width, item.bar.height], win.sh.rail_bar_px);
                const tile = Kit.all(win.page, o => o.icon === lk.icons.settings.sections[v.section] && o.tint !== undefined);
                verify(Qt.colorEqual(tile[0].tint, lk.palette.ring), "the tile's icon");
            }
        }

        // The page's tile shows the lit rail button's icon, read from the same field, so the two never differ.
        function test_the_tile_shows_the_lit_buttons_icon() {
            const [win] = opened("en");
            const v = Kit.copy(Fix.shown.en.view);
            const lit = v.rail.find(r => r.on);
            lit.icon = v.rail.find(r => !r.on).icon;
            show(win, v);
            const item = control(win, lit.name, Accessible.Button);
            const shown = Kit.all(item, o => o.icon !== undefined && o.tint !== undefined)[0].icon;
            const tile = Kit.all(win.page, o => o.visible && o.icon === shown && Qt.colorEqual(o.tint, N.lk.palette.ring));
            compare(tile.length, 1, "the tile shows " + lit.icon);
        }

        function test_the_rail_shows_each_sections_icon_and_fits_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        function test_the_rail_shows_each_sections_icon_and_fits(data) {
            const [win] = opened(data.tag);
            const rail = Fix.shown[data.tag].view.rail;
            compare(rail.length, 13);
            for (const r of rail) {
                const icons = Kit.all(control(win, r.name, Accessible.Button), o => o.icon !== undefined && o.tint !== undefined);
                compare(icons.map(i => i.icon), [win.lk.icons.settings.sections[r.icon]], r.name);
            }
            const lastKey = control(win, rail[12].name);
            verify(Kit.box(win, lastKey).y + lastKey.height <= win.height - win.sh.body_px[1] + win.sh.page.fit_px, "all 13 fit");
        }

        // Edge 15: rows, segments, the lit section and notes take the system colours only; each segment is a keycap
        // edged at rest, as every high-contrast keycap is.
        function test_high_contrast_takes_the_system_colours() {
            const [win] = opened("en", Hc.lk);
            const v = Kit.showing("en", "mode", false);
            show(win, v);
            const [p, r] = [Hc.lk.palette, Kit.row(v, "mode")];
            verify(Qt.colorEqual(Kit.texts(win.page, r.label)[0].color, p.pop_ink), "a row's label in WindowText");
            verify(Qt.colorEqual(Kit.texts(win.page, r.hint)[0].color, p.pop_muted), "its hint");
            const [lit, other] = caps(win, v, "mode", Accessible.RadioButton);
            verify(!lit.sunk && !other.sunk, "keycaps, not the sunken selector");
            const edged = k => edges(k, p.legend, Hc.lk.shape.line.px).length > 0;
            verify(edged(other) && edged(lit), "each edged in ButtonText");
            verify(Qt.colorEqual(word(lit).color, p.on_ink), "the lit word in the on ink");
            verify(Qt.colorEqual(word(other).color, p.legend), "another in ButtonText on Button");
            compare(shades(win.page), [], "no shadows");
            verify(Qt.colorEqual(Kit.texts(win.page, v.note)[0].color, p.legend_2_plate), "the note in WindowText");
            const item = control(win, v.rail.find(s => s.on).name, Accessible.Button);
            const icon = Kit.all(item, o => o.icon !== undefined && o.tint !== undefined)[0];
            verify(Qt.colorEqual(icon.tint, win.lk.sel_ink), "the lit section's icon in HighlightText");
        }
    }
}
