// The Settings window over a stand-in Settings object (P13): it opens from the gear key's or the tray's ask, once, and
// a second ask brings it forward; its header and rail come from the view; Close and Minimise ask for the focus back
// while it still shows; its taskbar icon is drawn in the theme; the hub places it and the grip moves it; the header
// keeps its names with no view and its line fits what is left; Arabic flips text only; high contrast takes the system
// colours.
import QtQuick
import QtTest
import "../qml"
import "fixtures/settings.js" as Fix
import "fixtures/ui-en.js" as En
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-light-contrast.js" as Hc
import "board.js" as Board

Item {
    id: root
    width: 200
    height: 100

    Component { id: setC; FakeSettings {} }
    Component { id: kbC; FakeKeyboard {} }
    Component { id: winC; SettingsWindow {} }
    Component { id: namesC; SetNames {} }

    TestCase {
        name: "settings_window"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // Every item under `item` for which `ok` holds.
        function all(item, ok, found) {
            found = found || [];
            if (ok(item))
                found.push(item);
            for (let i = 0; i < item.children.length; i++)
                all(item.children[i], ok, found);
            return found;
        }
        // The shown buttons under `item`, by reader name.
        function buttons(item) {
            return all(item, o => o.visible && o.Accessible.role === Accessible.Button);
        }
        function button(win, name) {
            const hits = buttons(win.contentItem).filter(o => o.Accessible.name === name);
            compare(hits.length, 1, name);
            return hits[0];
        }
        // A window in language `tag` (en or ar) over a stand-in, with look `lk`; the pointer reads `p`.
        function make(tag, lk, p) {
            const ui = tag === "ar" ? Ar : En;
            const settings = createTemporaryObject(setC, root, { lang: tag });
            const kb = createTemporaryObject(kbC, root, { pointer: p || null });
            const win = createTemporaryObject(winC, root, { settings: settings, keyboard: kb, lk: lk || N.lk, res: Board.resOf(lk || N.lk, ui), pollMs: 10, pageRows: En.settings.pageRows, tips: En.settings.tips });
            settings.win = win;
            return [win, settings, kb];
        }
        function view(tag) {
            return Fix.shown[tag].view;
        }
        // The window shown by an ask, as its maker asks it, drawn.
        function opened(tag, lk) {
            const made = make(tag, lk);
            made[0].ask();
            tryVerify(() => made[0].visible, 2000, "it shows");
            verify(waitForPolish(made[0]), "laid out");
            return made;
        }

        // Edges 8 and 9: a second ask brings the one window forward (the hub's asks: tst_settings_host).
        function test_an_ask_opens_it_once_and_a_second_brings_it_forward() {
            const [win, settings] = opened("en");
            compare(settings.calls.filter(c => c === "open"), ["open"]);
            win.ask();
            win.ask();
            verify(win.visible);
            compare(settings.calls.filter(c => c === "open"), ["open"], "no second open");
            compare(win.title, Fix.shown.en.title);
        }

        // The click kinds QML sends are the hub's (`kx_ui::settings_acts`).
        function test_the_click_names_are_the_hubs() {
            compare(createTemporaryObject(namesC, root).acts, Fix.acts);
        }

        // ADR-0064: a normal window in the taskbar that takes the focus, owned by none, with no maximise.
        function test_it_is_a_normal_window_that_takes_the_focus() {
            const [win] = make("en");
            verify(!(win.flags & Qt.WindowDoesNotAcceptFocus), "takes the focus");
            verify(!(win.flags & Qt.WindowStaysOnTopHint), "never on top");
            verify(!(win.flags & Qt.WindowMaximizeButtonHint), "no maximise");
            compare(win.transientParent, null);
        }

        function test_the_header_and_rail_come_from_the_view() {
            const [win] = opened("en");
            const v = view("en");
            verify(all(win.contentItem, o => o.visible && o.text === v.header).length === 1, v.header);
            for (const n of [v.names.minimise, v.names.close, v.names.grip])
                button(win, n);
            const rail = v.rail.map(r => button(win, r.name));
            compare(rail.length, 13);
            const lit = v.rail.filter(r => r.on).map(r => r.name);
            compare(rail.filter(b => b.checked).map(b => b.Accessible.name), lit);
            verify(rail[0].width >= win.sh.rail_px[0] - 1, "the rail's width");
        }

        // The gates find each rail button and header button by its id, in any language (kx-gates-p13.toml).
        function test_the_rail_and_header_buttons_carry_their_gate_ids() {
            const names = createTemporaryObject(namesC, root);
            const uid = (group, part) => group + "." + part;
            for (const tag of ["en", "ar"]) {
                const [win] = opened(tag);
                const v = view(tag);
                for (const r of v.rail)
                    compare(button(win, r.name).Accessible.id, uid(names.ids.rail, r.id), tag + " " + r.id);
                const head = [[v.names.grip, names.ids.grip], [v.names.minimise, names.ids.minimise], [v.names.close, names.ids.close]];
                for (const [name, part] of head)
                    compare(button(win, name).Accessible.id, uid(names.ids.head, part), tag + " " + part);
                win.visible = false;
            }
        }

        function test_a_rail_click_asks_for_its_section() {
            const [win, settings] = opened("en");
            const r = view("en").rail[2];
            mouseClick(button(win, r.name));
            compare(settings.calls[settings.calls.length - 1], [Fix.acts.section, "", r.id, 0].join(" "));
        }

        // Edge 6: Close writes and gives the focus back while the window still has it, then hides.
        function test_close_asks_for_the_focus_back_while_it_still_shows_then_hides() {
            const [win, settings] = opened("en");
            mouseClick(button(win, view("en").names.close));
            compare(settings.calls[settings.calls.length - 1], "close shown");
            verify(!win.visible);
            win.ask();
            tryVerify(() => win.visible, 2000, "it opens again");
            compare(settings.calls.filter(c => c === "open").length, 2);
        }

        function test_minimise_asks_for_the_focus_back_while_it_still_shows() {
            const [win, settings] = opened("en");
            mouseClick(button(win, view("en").names.minimise));
            compare(settings.calls[settings.calls.length - 1], "minimised shown");
        }

        // The taskbar icon: the settings-2 glyph on the accent tile, drawn at run time and handed over by the title.
        function test_its_icon_is_drawn_and_handed_over() {
            const [win, settings] = opened("en");
            tryVerify(() => settings.calls.indexOf("icon " + win.title) >= 0, 2000, "the icon is set");
            verify(settings.icon !== null);
            // The tile hides under the plate and a test grab reads the window, which offscreen cuts in Qt units, so the
            // tile comes up to the window's corner for the grab.
            win.picture.anchors.centerIn = undefined;
            [win.picture.x, win.picture.y, win.picture.z] = [0, 0, win.plate.z + 1];
            // A drawn frame: the test reads its pixels.
            waitForRendering(win.contentItem);
            const img = grabImage(win.picture);
            verify(img.width > 0 && img.height > 0, "not empty");
            // The grab is in device pixels from the tile's corner, cut at its size in Qt units (tst_keys); left of the
            // glyph, halfway down, is the tile.
            const [dpr, side] = [win.devicePixelRatio, win.picture.side];
            const tile = img.pixel(Math.round(side * 0.06 * dpr), Math.round(side / 2 * dpr));
            verify(Qt.colorEqual(tile, N.lk.palette.enter), "the accent tile: " + tile);
        }

        // The grip: a click starts, the window follows the pointer, the next click ends and the place is saved.
        function test_the_grip_moves_it_and_saves_the_place() {
            const [win, settings, kb] = make("en", null, { x: 400, y: 300 });
            win.ask();
            tryVerify(() => win.visible, 2000);
            const x0 = win.x;
            mouseClick(button(win, view("en").names.grip));
            kb.pointer = { x: 450, y: 320 };
            const step = 50 / win.screen.devicePixelRatio;
            tryVerify(() => Math.abs(win.x - (x0 + step)) < 1, 2000, "it follows");
            const catcher = all(win.contentItem, o => o.visible && o.Accessible.id === "catch")[0];
            verify(catcher, "the catcher lies over the window while it moves");
            mouseClick(catcher);
            verify(!win.mover.busy, "the second click ends it");
            verify(settings.calls.some(c => c.startsWith("moved ")), "the place is saved");
        }

        // It opens where the hub places it for its size, the keyboard hidden here; with no screen, centred on its own.
        function test_it_opens_where_the_hub_places_it_else_centred() {
            const [win, settings] = make("en");
            settings.spotJson = JSON.stringify({ x: 120, y: 80 });
            win.ask();
            tryVerify(() => win.visible, 2000);
            const size = win.sh.size_px;
            verify(settings.calls.indexOf(["place", "null", size[0], size[1]].join(" ")) >= 0, settings.calls);
            // A window's place is whole, so a scale's fraction rounds.
            fuzzyCompare(win.x, 120 / win.screen.devicePixelRatio, 1);
            fuzzyCompare(win.y, 80 / win.screen.devicePixelRatio, 1);
            const [other] = make("en");
            other.ask();
            tryVerify(() => other.visible, 2000);
            const sc = other.screen;
            fuzzyCompare(other.x, sc.virtualX + (sc.width - other.width) / 2, 1);
        }

        // Before the desk the view is null; the header's buttons keep the hub's names.
        function test_with_no_view_the_header_buttons_keep_their_names() {
            const [win, settings] = make("en");
            settings.bare = true;
            win.ask();
            tryVerify(() => win.visible, 2000);
            const head = Fix.shown.en.head;
            for (const n of [head.minimise, head.close, head.grip])
                verify(n && button(win, n), n);
        }

        // The line takes what the other header parts leave, so a new part never pushes Close off the window.
        function test_the_header_line_takes_what_the_other_parts_leave() {
            const [win] = opened("en");
            const row = all(win.contentItem, o => o.visible && o.text === view("en").header)[0].parent;
            const extra = Qt.createQmlObject("import QtQuick; Item { width: 30; height: 10 }", row);
            const last = () => row.children[row.children.length - 1];
            tryVerify(() => last() === extra && extra.x > 0, 2000, "laid out");
            verify(extra.x + extra.width <= row.width + 0.5, "the last part fits: " + (extra.x + extra.width));
            extra.destroy();
        }

        // Arabic flips the text only: the header keeps its order and the rail stays on the left.
        function test_arabic_flips_text_only() {
            const [win] = opened("ar");
            const v = view("ar");
            verify(v.rtl);
            const line = all(win.contentItem, o => o.visible && o.text === v.header)[0];
            compare(line.horizontalAlignment, Text.AlignRight);
            verify(!win.contentItem.LayoutMirroring.enabled);
            const close = button(win, v.names.close);
            const grip = button(win, v.names.grip);
            verify(grip.mapToItem(null, 0, 0).x < close.mapToItem(null, 0, 0).x, "grip left of Close");
            const rail = button(win, v.rail[0].name);
            verify(rail.mapToItem(null, 0, 0).x < win.width / 2, "the rail on the left");
        }

        // Edge 15: high contrast draws in the system's colours, outlined; what sits on Highlight takes HighlightText.
        function test_high_contrast_takes_the_system_colours() {
            const [win, settings, kb] = make("en", Hc.lk, { x: 400, y: 300 });
            win.ask();
            tryVerify(() => win.visible, 2000);
            verify(waitForPolish(win), "laid out");
            const [v, p] = [view("en"), Hc.lk.palette];
            verify(Qt.colorEqual(win.plate.color, p.plate), "the theme plate, the system's colour");
            compare(win.plate.border.width, Hc.lk.shape.line.px);
            const ink = (item, ok) => all(item, ok)[0];
            const tint = b => ink(b, o => o.tint !== undefined && o.icon !== undefined).tint;
            const word = b => ink(b, o => o.font !== undefined && o.text === b.Accessible.name).color;
            verify(Qt.colorEqual(ink(win.contentItem, o => o.text === v.header).color, p.pop_ink), "the header line, in WindowText");
            verify(Qt.colorEqual(tint(button(win, v.names.close)), p.legend_2_plate), "a header button");
            const lit = v.rail.find(r => r.on);
            verify(Qt.colorEqual(word(button(win, lit.name)), Hc.lk.sel_ink), "the lit section, on Highlight");
            const other = v.rail.find(r => !r.on);
            verify(Qt.colorEqual(word(button(win, other.name)), p.pop_ink), "another section, in WindowText");
            // The grip starts as a reader's press does, so the pointer never hovers it and it shows lit alone.
            const grip = button(win, v.names.grip);
            grip.clicked();
            verify(win.mover.busy, "moving");
            verify(Qt.colorEqual(tint(grip), Hc.lk.sel_ink), "the lit grip, on Highlight");
            mouseClick(all(win.contentItem, o => o.visible && o.Accessible.id === "catch")[0]);
            verify(!win.mover.busy, "the second click ends it");
        }

        // The hub's close writes what waits, so the window's wait for the next write ends with it.
        function test_a_close_ends_the_wait_for_the_next_write() {
            const [win, settings] = opened("en");
            settings.wait = 600000;
            mouseClick(button(win, view("en").rail[1].name));
            verify(win.writes.running, "a write waits");
            win.shut();
            verify(!win.visible, "it hides");
            verify(!win.writes.running, "the wait ends");
        }

        // A change waits for its quiet, then is written.
        function test_a_waiting_write_goes_when_the_hub_says() {
            const [win, settings] = opened("en");
            settings.wait = 0;
            mouseClick(button(win, view("en").rail[1].name));
            tryVerify(() => settings.calls.indexOf("apply") >= 0, 2000, "written");
        }
    }
}
