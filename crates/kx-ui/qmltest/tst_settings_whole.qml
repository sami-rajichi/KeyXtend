// Settings cuts no word of a row (ADR-0119): at every size, down to the least, in each language and theme, a label and
// hint stand whole, in more slots and over their control where one slot would cut them; and no action covers the pager.
import QtQuick
import QtTest
import "../qml"
import "setkit.js" as Kit
import "fixtures/settingsparts.js" as Parts
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-dark.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_whole"
        host: root

        readonly property var looks: [N.lk, E.lk, D.lk]
        readonly property var sh: N.lk.shape.settings
        // The least size, the least width at the usual height, the usual size at the least height, and one between them.
        readonly property var sizes: [sh.least_px, [sh.least_px[0], sh.size_px[1]], [sh.size_px[0], sh.least_px[1]], [(sh.least_px[0] + sh.size_px[0]) / 2, (sh.least_px[1] + sh.size_px[1]) / 2]]

        // The window in language `tag` and look `lk`, `at` units wide and high, and its stand-in.
        function sized(tag, lk, at) {
            const [win, settings] = opened(tag, lk);
            settings.capped = true;
            resized(win, settings, at);
            win.read();
            return [win, settings];
        }
        // Has the hub place `win` at the size `at`.
        function resized(win, settings, at) {
            settings.spotJson = JSON.stringify({ x: 0, y: 0, w: at[0], h: at[1] });
            win.place();
            tryVerify(() => win.contentItem.width === at[0] && win.contentItem.height === at[1], 2000, "the new size");
            verify(waitForPolish(win), "laid out");
        }
        // `o`'s box in the page of `win`.
        function boxed(win, o) {
            const at = o.mapToItem(win.page, 0, 0);
            return [at.x, at.y, at.x + o.width, at.y + o.height];
        }
        function inside(a, b) {
            // Centring moves a text to a whole unit.
            const tol = 2 * sh.page.fit_px;
            return a[0] >= b[0] - tol && a[1] >= b[1] - tol && a[2] <= b[2] + tol && a[3] <= b[3] + tol;
        }

        function test_every_word_of_every_row_stands_whole_data() {
            const all = [];
            for (const l of looks)
                for (const t of Kit.langs)
                    for (const at of sizes)
                        all.push({ tag: [l.look.id, t, at.join("x")].join("-"), lk: l, lang: t, at: at });
            return all;
        }
        function test_every_word_of_every_row_stands_whole(data) {
            const [win] = sized(data.lang, data.lk, data.at);
            const [cut, out] = [[], []];
            for (const v of Kit.lists(data.lang))
                for (const p of Kit.split(win, v, win.page.rows)) {
                    show(win, p);
                    const foot = Kit.all(win.page, o => o.pager !== undefined && o.clickOnly !== undefined)[0];
                    for (const r of p.rows.filter(r => r.head)) {
                        const row = rowOf(win, r);
                        const all = Kit.all(row, o => o.visible && o.truncated !== undefined && !!o.text);
                        cut.push(...all.filter(o => o.truncated).map(o => r.key + ": " + o.text));
                        const own = boxed(win, row);
                        const parts = Kit.all(row, o => o === row.words && o.visible || heard(o) && o !== row).map(o => boxed(win, o));
                        const [words, ...keys] = parts;
                        if (own[3] > foot.y || !parts.every(b => inside(b, own)))
                            out.push(r.key + ": leaves its row " + JSON.stringify([own].concat(parts)));
                        if (keys.some(k => k[0] < words[2] && words[0] < k[2] && k[1] < words[3] && words[1] < k[3]))
                            out.push(r.key + ": its control lies on its words");
                    }
                }
            compare(cut, [], "cut");
            compare(out, [], "out of place");
        }

        // The hub pages by what the window measured, in the read that shows a list or a new size, and a click on a row
        // measures nothing anew.
        function test_the_window_tells_the_hub_once_what_a_list_needs() {
            const [win, settings] = sized("en", N.lk, sh.size_px);
            settings.growing = true;
            settings.page = Kit.showing("en", "keep_days", false);
            win.read();
            compare(JSON.parse(settings.needs), [], "whole at the usual size");
            const all = win.view.rows.length;
            resized(win, settings, [sh.least_px[0], sh.size_px[1]]);
            const need = JSON.parse(settings.needs).find(n => n.key === "keep_days");
            compare([need.slots, need.under], [2, true], "narrow");
            verify(win.view.rows.length < all, "fewer rows a page");
            const row = rowOf(win, win.view.rows.find(r => r.key === "keep_days"));
            verify(row.under && row.fitting, "it shows so at once");
            const told = settings.needs;
            settings.needs = "[]";
            settings.page.rows.find(r => r.key === "keep_days").value = "1";
            win.read();
            compare(settings.needs, "[]", "the same list is not measured again");
            win.regauge();
            tryCompare(settings, "needs", told, 2000, "new fonts are");
        }

        // Before the window has its size every word would be cut, and the hub would page by that.
        function test_a_window_without_its_size_asks_for_no_slots() {
            const [win, settings] = opened("en", N.lk);
            compare(settings.needs, "[]", "at once");
            tryVerify(() => win.contentItem.width === win.width, 2000, "its size");
            compare(settings.needs, "[]", "and with its size");
        }

        function test_no_action_reaches_the_pager_at_any_width_data() {
            const all = [];
            for (const l of looks)
                for (const t of Kit.langs)
                    all.push({ tag: l.look.id + "-" + t, lk: l, lang: t });
            return all;
        }
        function test_no_action_reaches_the_pager_at_any_width(data) {
            const [win, settings] = sized(data.lang, data.lk, sh.least_px);
            const v = Kit.copy(Parts.views[data.lang].ticked);
            v.arrange.save.name = v.arrange.save.name.replace(/\d+/, "10");
            v.pages = 4;
            show(win, v);
            const worded = [];
            for (let w = sh.least_px[0]; w <= sh.size_px[0]; w += 10) {
                resized(win, settings, [w, sh.size_px[1]]);
                const keys = Kit.all(win.page, o => heard(o, Accessible.Button) && o.mapToItem(win.page, 0, 0).y > win.page.room);
                const at = keys.map(o => boxed(win, o)).sort((a, b) => a[0] - b[0]);
                compare(at.length, 4, w + ": Clear, the pager's two and Save order");
                verify(at.every((b, n) => n === 0 || b[0] - at[n - 1][2] > sh.page.fit_px), w + ": " + JSON.stringify(at));
                const save = keys.find(o => o.Accessible.name === v.arrange.save.name);
                worded.push(Kit.texts(save, v.arrange.save.name).length);
            }
            compare(worded.slice(-1), [1], "its words where they fit");
        }
    }
}
