// Long text draws by distance field (P13 memory, owner 2026-12-04): every text Settings draws on every page, but the
// typing field, a key's cap, a strip's chip and its tip, which it shows as the keyboard, the strip and every tip do, and
// the clipboard panel's row titles. The keyboard's own text keeps curves, as the panel's other text does.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "clipkit.js" as Clip
import "pointer.js" as Pointer
import "setkit.js" as Kit
import "fixtures/settingslists.js" as Lists
import "fixtures/settingsparts.js" as Parts
import "fixtures/settingstranslate.js" as Translate
import "fixtures/ui-en.js" as En
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    Component { id: setC; FakeSettings {} }
    Component { id: kbC; FakeKeyboard {} }
    Component { id: uiC; FakeUi {} }
    Component { id: setWinC; SettingsWindow {} }
    Component { id: kbWinC; KbWindow {} }

    TestCase {
        id: test

        name: "long_text"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // Whether `o` draws text.
        function isText(o) {
            return o.renderType !== undefined && o.font !== undefined;
        }
        // The texts under `item`, but under a key's cap, a strip's chip or tip or a typing field's well, which keep curves.
        function drawn(item, found) {
            found = found || [];
            const key = item.topColour !== undefined && item.hovered !== undefined;
            const chip = item.chip !== undefined && item.acted !== undefined;
            const well = [...item.children].some(c => c.cursorVisible !== undefined);
            let band = item.parent;
            while (band && band.caps === undefined)
                band = band.parent;
            const tip = !!band && band.tip === item;
            if (key || chip || well || tip)
                return found;
            if (isText(item))
                found.push(item);
            for (const c of item.children)
                drawn(c, found);
            return found;
        }
        // Every page and case of every Settings fixture in language `tag`, but a fixture's plain words, each open app's
        // icon drawn as the kit's picture, as qmltestrunner has no apps provider.
        function pages(tag) {
            const of = set => Object.keys(set[tag]).map(k => Kit.copy(set[tag][k]));
            const all = Kit.every(tag).concat(of(Lists.views), of(Parts.views), of(Translate.views)).filter(v => !!v.rail);
            for (const v of all)
                for (const r of v.apps ? v.apps.rows : [])
                    r.icon = r.icon ? Clip.picture : null;
            return all;
        }
        // The Settings window in language `tag`, shown at its size, so it asks for no view of its own any more.
        function settings(tag) {
            const ui = tag === "ar" ? Ar : En;
            const s = createTemporaryObject(setC, root, { lang: tag });
            const win = createTemporaryObject(setWinC, root, { settings: s, keyboard: createTemporaryObject(kbC, root), lk: N.lk, res: Board.resOf(N.lk, ui), pollMs: 10, pageRows: En.settings.pageRows, tips: En.settings.tips });
            win.ask();
            tryVerify(() => win.visible, 2000, "it shows");
            Pointer.sized(test, win);
            return win;
        }

        function test_settings_text_draws_by_distance_field_on_every_page() {
            for (const tag of ["en", "ar"]) {
                const win = settings(tag);
                for (const v of pages(tag)) {
                    win.view = v;
                    verify(waitForPolish(win), "laid out");
                    const texts = drawn(win.contentItem);
                    verify(texts.length > 0, v.title);
                    const curved = texts.filter(t => t.renderType !== Text.QtRendering).map(t => t.text);
                    compare(curved, [], tag + " " + v.title);
                }
                win.visible = false;
            }
        }

        function test_the_typing_field_keeps_curves() {
            const win = settings("en");
            const v = Kit.copy(Lists.views.en.typed);
            win.view = v;
            verify(waitForPolish(win), "laid out");
            const field = Kit.all(win.contentItem, o => o.cursorVisible !== undefined && o.renderType !== undefined);
            verify(field.length > 0 && field.every(f => f.renderType === TextInput.CurveRendering), "G7 reads its ink");
            win.visible = false;
        }

        // Translate into's tip over its strip keeps curves, as every other tip does.
        function test_the_strips_tip_keeps_curves_as_every_tip_does() {
            const win = settings("en");
            win.view = Kit.copy(Translate.views.en.chosen);
            verify(waitForPolish(win), "laid out");
            const bands = Kit.all(win.contentItem, o => o.caps !== undefined && o.tip !== undefined);
            compare(bands.length, 1, "the band");
            const said = Kit.all(bands[0].tip, isText);
            verify(said.length > 0 && said.every(t => t.renderType === Text.CurveRendering), "the tip by curves");
            win.visible = false;
        }

        // The panel's row titles draw by distance field; its other text and the keyboard's keep curves.
        function test_clip_titles_draw_by_distance_field_and_the_keyboard_by_curves() {
            const win = createTemporaryObject(kbWinC, root, { ui: createTemporaryObject(uiC, root), keyboard: createTemporaryObject(kbC, root) });
            Pointer.through([win]);
            win.visible = true;
            verify(waitForPolish(win), "laid out");
            const v = Clip.view("en", "list");
            win.ui.clipView = v;
            tryVerify(() => !!win.clips && win.clips.pane.visible, 2000, "the panel shows");
            verify(waitForPolish(win.clips.pane), "laid out");
            const titles = v.rows.map(r => r.title);
            const texts = Board.all(win.clips.pane.contentItem, o => isText(o) && o.visible && o.text !== "");
            const rows = texts.filter(t => titles.indexOf(t.text) >= 0);
            verify(rows.length > 0, "the titles show");
            verify(rows.every(t => t.renderType === Text.QtRendering), "titles by distance field");
            const rest = texts.filter(t => titles.indexOf(t.text) < 0);
            verify(rest.length > 0 && rest.every(t => t.renderType === Text.CurveRendering), "the rest by curves");
            const keys = Board.all(win.contentItem, o => isText(o) && o.visible && o.text !== "");
            verify(keys.length > 0 && keys.every(t => t.renderType === Text.CurveRendering), "the keyboard by curves");
            win.ui.clipView = null;
            win.visible = false;
        }
    }
}
