// Settings fits a small work area (P15): at each size the hub cuts the window to, down to the least, every page and
// sub-page draws whole above its footer and inside the window, its slots at their least; a new scale or work area fits
// it again, the rows and their view change together, a feature's words stay in its card, and Arabic still flips text
// only.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "setkit.js" as Kit
import "clipkit.js" as Clip
import "fixtures/settings.js" as Fix
import "fixtures/settingsparts.js" as Parts
import "fixtures/settingslists.js" as Lists
import "fixtures/settingstranslate.js" as Tr
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_fit"
        host: root

        readonly property var sh: N.lk.shape.settings
        // The hub's answers (tests/hub/settings/place.rs): a 960 by 492 work area cuts the height, 1366 by 768 at 150 %
        // cuts it more, and under the least size the window takes the least from the work area's start.
        readonly property var cut: ({ x: 40, y: 8, w: sh.size_px[0], h: 476 })
        // A screen the window stands on, which tests move.
        readonly property string screenAt: "import QtQuick; QtObject { property string name: 'A'; property real virtualX: 0; property real virtualY: 0; property real width: 1920; property real height: 1080; property real desktopAvailableWidth: 1920; property real desktopAvailableHeight: 1040 }"
        readonly property var sizes: [cut, { x: 243, y: 8, w: sh.size_px[0], h: 448 }, { x: 0, y: 0, w: sh.least_px[0], h: sh.least_px[1] }]

        // The window in language `tag` with look `lk` (Native light by default), at the place and size `at` the hub answers,
        // the fit capped as the hub caps it.
        function fitted(tag, at, lk) {
            const [win, settings] = opened(tag, lk);
            settings.capped = true;
            settings.spotJson = JSON.stringify(at);
            win.place();
            win.read();
            verify(waitForPolish(win), "laid out");
            compare([win.width, win.height], [at.w, at.h], "the hub's size");
            tryVerify(() => settings.rooms[settings.rooms.length - 1] === win.page.room, 2000, "the hub told the room");
            return [win, settings];
        }
        // Each size in each language, as test data.
        function sized() {
            return sizes.reduce((all, at) => all.concat(Kit.langs.map(lang => ({ tag: lang + " " + at.w + "x" + at.h, lang: lang, at: at }))), []);
        }
        function footOf(win) {
            return Kit.all(win.page, o => o.pager !== undefined && o.clickOnly !== undefined)[0];
        }
        // `o`'s box in `win` from its two corners, so a scaled part counts as drawn.
        function span(win, o) {
            const a = o.mapToItem(win.contentItem, 0, 0);
            const b = o.mapToItem(win.contentItem, o.width, o.height);
            return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), w: Math.abs(b.x - a.x), h: Math.abs(b.y - a.y) };
        }
        // Whether box `b` lies in box `c`.
        function within(b, c, tol) {
            return b.x >= c.x - tol && b.y >= c.y - tol && b.x + b.w <= c.x + c.w + tol && b.y + b.h <= c.y + c.h + tol;
        }
        // A shown text, icon or control, and what the checks call it.
        function drawn(o) {
            return o.visible && o.width > 0 && o.height > 0 && ((o.font !== undefined && !!o.text) || (o.share !== undefined && !!o.icon) || heard(o));
        }
        function said(o) {
            return o.text || o.icon || o.Accessible.name || String(o);
        }
        // Whether `o` lies in a picture, which may shrink: Keyboard parts' preview or Translate's strip.
        function pictured(o) {
            for (let at = o.parent; at; at = at.parent)
                if (at.preview === true || at.picture === true)
                    return true;
            return false;
        }
        // The nearest control `o` is part of, under the page.
        function ownerOf(win, o) {
            for (let at = o.parent; at && at !== win.page; at = at.parent)
                if (heard(at))
                    return at;
            return null;
        }
        // Checks that every text, icon and control on the page lies inside the window and above the footer, each text
        // and icon whole in its control, no two controls overlap, and every text outside a picture keeps its size, though
        // it may elide. `at` names the view.
        function placed(win, at) {
            const tol = sh.page.fit_px;
            const foot = footOf(win);
            const top = span(win, foot);
            verify(within(top, { x: 0, y: 0, w: win.width, h: win.height }, tol), at + ": the footer inside, " + top.y);
            const under = Kit.all(foot, () => true);
            const parts = Kit.all(win.page, o => drawn(o) && under.indexOf(o) < 0);
            const room = { x: 0, y: 0, w: win.width, h: top.y };
            compare(parts.filter(o => !within(span(win, o), room, tol)).map(o => said(o) + " " + JSON.stringify(span(win, o))), [], at + ": above the footer, inside the window");
            // A text may also pass its control by a device pixel, as `SetWords.lines` lets a line miss by less than that.
            const loose = o => o.font !== undefined ? tol + 1 / win.devicePixelRatio : tol;
            const cut = parts.filter(o => !heard(o) && ownerOf(win, o) && !within(span(win, o), span(win, ownerOf(win, o)), loose(o)));
            compare(cut.map(said), [], at + ": whole in its control");
            const shrunk = parts.filter(o => o.font !== undefined && !pictured(o) && Math.abs(span(win, o).h - o.height) > tol);
            compare(shrunk.map(said), [], at + ": text at its size");
            const ctl = parts.filter(o => heard(o));
            const hit = (a, b) => Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x) > tol && Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y) > tol;
            const over = [];
            for (let i = 0; i < ctl.length; i++)
                for (let j = i + 1; j < ctl.length; j++)
                    if (ownerOf(win, ctl[j]) !== ctl[i] && ownerOf(win, ctl[i]) !== ctl[j] && hit(span(win, ctl[i]), span(win, ctl[j])))
                        over.push(said(ctl[i]) + " / " + said(ctl[j]));
            compare(over, [], at + ": no controls overlap");
        }
        // Checks that every slot keeps its least height.
        function slotted(win, at) {
            verify(win.page.slot >= sh.page.slot_least_px - sh.page.fit_px, at + ": a slot of " + win.page.slot);
        }
        // View `v`'s rows in `win` split as the hub pages them at `per` slots, each page a view; the lists cut to `per` rows
        // and Translate's languages to `langs`.
        function pagesOf(win, v, per, langs) {
            if (v.translate)
                v.translate.rows = v.translate.rows.slice(0, langs);
            for (const r of v.apps ? v.apps.rows : [])
                r.icon = r.icon ? Clip.picture : null;
            for (const l of [v.apps, v.endings])
                if (l && l.rows)
                    l.rows = l.rows.slice(0, per);
            if (v.features)
                v.features = v.features.slice(0, per);
            return Kit.split(win, v, per);
        }
        // Shows each of `views` in `win` paged as the hub pages it, and checks each page.
        function each(win, views, at) {
            const step = sh.page.slot_least_px + sh.page.slot_px[1];
            // The languages of their least height that fit under Translate's band, as the hub counts them.
            const langs = Math.max(1, Math.floor((win.page.room - sh.langs.band_px[0]) / (sh.page.slot_least_px + sh.lists.row_px[1])));
            for (const v of views)
                for (const p of pagesOf(win, v, win.page.rows, Math.min(win.page.rows, langs))) {
                    show(win, p);
                    const named = at + " " + p.title + " " + p.pageText + " " + p.rows.map(r => r.key);
                    placed(win, named);
                    slotted(win, named);
                }
        }

        function test_every_page_fits_its_window_data() {
            return sized();
        }
        // Edges 1 and 3: each size holds the rows that fit, its slots at their least, a page of cards whole.
        function test_every_page_fits_its_window(data) {
            const [win] = fitted(data.lang, data.at);
            verify(win.page.rows <= En.settings.pageRows, "never more than page_rows");
            each(win, Kit.every(data.lang), data.tag);
        }

        function test_every_sub_page_fits_its_window_data() {
            return sized();
        }
        // Keyboard parts with its preview, Arrange, the lists and Translate into, at each size.
        function test_every_sub_page_fits_its_window(data) {
            const [win] = fitted(data.lang, data.at);
            const of = set => Object.keys(set).map(k => set[k]).filter(v => !!v && Array.isArray(v.rows)).map(Kit.copy);
            const tr = Tr.views[data.lang];
            each(win, of(Parts.views[data.lang]).concat(of(Lists.views[data.lang]), of(tr), tr.pages.map(Kit.copy)), data.tag);
        }

        function test_abouts_texts_stand_whole_at_the_least_size_data() {
            return [N, E, D].reduce((all, l) => all.concat(Kit.langs.map(t => ({ tag: l.lk.look.id + " " + t, lang: t, lk: l.lk }))), []);
        }
        // P14: a tile and a control narrow About's rows, so each look and language has texts short enough to stand whole
        // there, and the switch's name takes one line; so do a page that did not open, its line the address alone, and
        // a folder that did not open, its note whole. The heading alone may cut the section's name and the page's.
        function test_abouts_texts_stand_whole_at_the_least_size(data) {
            const [win] = fitted(data.lang, sizes[sizes.length - 1], data.lk);
            const seen = [];
            const missed = ["missed", "folder"].map(n => Kit.caseView(data.lang, n));
            for (const v of [Kit.about(data.lang, 0), Kit.about(data.lang, 1)].concat(missed))
                for (const p of pagesOf(win, v, win.page.rows, win.page.rows)) {
                    show(win, p);
                    const cut = Kit.all(win.page, o => o.visible && o.truncated === true && [p.title, p.sub.name].indexOf(o.text) < 0);
                    compare(cut.map(o => o.text), [], "cut");
                    seen.push(...p.rows.map(r => r.key));
                    for (const r of p.rows.filter(r => r.key === "look"))
                        compare(Kit.texts(rowOf(win, r).words, r.label).map(o => o.lineCount), [1], r.label);
                    for (const r of p.rows.filter(r => !!r.note))
                        compare(Kit.texts(rowOf(win, r).words, r.note).length, 1, r.note);
                }
            const [rows, last] = [["look", "maker", "website", "problems"], ["licence", "parts"]];
            compare(seen, rows.concat(last, rows, last));
        }

        function test_each_feature_keeps_its_words_whole_beside_its_controls_data() {
            return sized();
        }
        // P15: a feature's words stay in its card, never narrower than Try again, which shows its word at the theme's
        // width and its icon alone, keeping its name, in Arabic at the least size.
        function test_each_feature_keeps_its_words_whole_beside_its_controls(data) {
            const [win] = fitted(data.lang, data.at);
            const v = Lists.views[data.lang].features;
            show(win, pagesOf(win, Kit.copy(v), win.page.rows, win.page.rows)[0]);
            const worded = [];
            for (const card of Kit.all(win.page, o => o.visible && o.item === true && o.f !== undefined)) {
                const at = data.tag + " " + card.f.id;
                const words = Kit.all(card, o => o.visible && o.font !== undefined && !!o.text && !ownerOf(win, o));
                compare(words.filter(o => !within(span(win, o), span(win, card), sh.page.fit_px)).map(said), [], at + ": in its card");
                const again = Kit.all(card, o => heard(o, Accessible.Button) && o.Accessible.name === v.names.retry);
                compare(again.length, card.f.retry ? 1 : 0, at + ": Try again by its name");
                const name = Kit.texts(card, card.f.name)[0];
                verify(again.every(k => name.width >= k.width), at + ": its words " + name.width + " wide");
                worded.push(...again.map(k => Kit.texts(k, v.names.retry).length === 1));
            }
            verify(worded.length > 0, data.tag + ": a card offers Try again");
            if (data.at.w === sh.size_px[0])
                verify(worded.every(w => w), data.tag + ": Try again's word, where it fits");
            if (data.lang === "ar" && data.at.w === sh.least_px[0])
                verify(worded.some(w => !w), data.tag + ": Try again's icon alone, where its word does not fit");
        }

        // At the theme's size the page holds `[ui] page_rows` slots of the mock-up's height, as before.
        function test_at_the_theme_size_nothing_changes() {
            const [win, settings] = opened("en");
            settings.capped = true;
            win.read();
            verify(waitForPolish(win), "laid out");
            compare([win.width, win.height], sh.size_px, "the theme's size");
            tryVerify(() => settings.rooms[settings.rooms.length - 1] === win.page.room, 2000, "the hub told the room");
            compare(win.page.rows, En.settings.pageRows);
            fuzzyCompare(win.page.slot, sh.page.slot_px[0], 1e-3, "the mock-up's slot");
            placed(win, "the theme's size");
        }

        // Edge 2: a new scale asks the hub again, and the size and the rows follow its answer.
        function test_a_new_scale_fits_the_window_and_its_rows_again() {
            const [win, settings] = fitted("en", cut);
            settings.spotJson = JSON.stringify(sizes[2]);
            const asked = () => settings.calls.filter(c => c.startsWith("place ")).length;
            const before = asked();
            const r = Kit.all(win.contentItem, o => o.keep !== undefined)[0];
            r.ratio = r.ratio * 2;
            compare(asked(), before + 1, "asked again");
            tryCompare(win, "height", sizes[2].h, 2000, "the new size");
            tryVerify(() => win.page.rows < En.settings.pageRows, 2000, "fewer fit: " + win.page.rows);
        }

        // Edge 2: a new resolution or a moved taskbar on the same screen asks the hub again, and the size follows.
        function test_a_new_work_area_fits_the_window_again() {
            const [win, settings] = fitted("en", cut);
            verify(win.area.indexOf("undefined") < 0, "the screen's name, place, size and work area heard: " + win.area);
            const asked = () => settings.calls.filter(c => c.startsWith("place ")).length;
            let before = asked();
            win.display = createTemporaryQmlObject(screenAt, root);
            tryVerify(() => asked() > before, 2000, "a new screen asks");
            before = asked();
            win.display.width = 1600;
            tryVerify(() => asked() > before, 2000, "a new resolution asks");
            settings.spotJson = JSON.stringify(sizes[2]);
            before = asked();
            win.display.desktopAvailableHeight = 1000;
            tryVerify(() => asked() > before, 2000, "a moved taskbar asks");
            tryCompare(win, "height", sizes[2].h, 2000, "the new size");
        }

        // An X11 desktop maximises a window that may take another size, GNOME a big one as it opens; held, it may not.
        // Checked before its first show, as the offscreen platform warns of a shown window's bounds.
        function test_held_it_is_its_own_size_alone() {
            const settings = createTemporaryObject(setC, root, { lang: "en", spotJson: JSON.stringify(cut) });
            const kb = createTemporaryObject(kbC, root, { pointer: null });
            const res = Board.resOf(N.lk, En);
            const win = createTemporaryObject(winC, root, { settings: settings, keyboard: kb, lk: N.lk, res: res, pollMs: 10, pageRows: En.settings.pageRows, tips: false, held: false });
            const bounds = () => [win.minimumWidth, win.maximumWidth, win.minimumHeight, win.maximumHeight];
            win.place();
            const free = bounds();
            verify(free[0] < cut.w && free[1] > cut.w && free[2] < cut.h && free[3] > cut.h, "free: " + free);
            win.held = true;
            compare(bounds(), [cut.w, cut.w, cut.h, cut.h], "held at its size");
            settings.spotJson = JSON.stringify(sizes[2]);
            win.place();
            compare(bounds(), [sizes[2].w, sizes[2].w, sizes[2].h, sizes[2].h], "and at its new one");
        }

        // Edge 2: a move to another screen of the same size asks the hub again, as that screen's work area may differ.
        function test_another_screen_of_the_same_size_fits_the_window_again() {
            const [win, settings] = fitted("en", cut);
            const asked = () => settings.calls.filter(c => c.startsWith("place ")).length;
            win.display = createTemporaryQmlObject(screenAt, root);
            tryVerify(() => win.placedIn === win.area, 2000, "placed for it");
            let before = asked();
            win.display.virtualX = win.display.width;
            win.display.name = "B";
            tryVerify(() => asked() > before, 2000, "a screen to the right asks");
            before = asked();
            win.display.virtualY = win.display.height;
            tryVerify(() => asked() > before, 2000, "a screen below asks");
        }

        // A new count read with the window's other words builds the page once: the fit's view is the read's.
        function test_a_new_count_on_a_read_reads_the_view_once() {
            const [win, settings] = fitted("en", sizes[2]);
            settings.capped = false;
            win.read();
            compare(win.rows, En.settings.pageRows, "uncapped");
            settings.capped = true;
            const reads = settings.reads;
            win.read();
            verify(win.rows < En.settings.pageRows, "fewer fit: " + win.rows);
            compare(settings.reads - reads, 1, "one read");
        }

        // A new count of slots comes with the view the hub pages for it, in one step, never a frame apart.
        function test_the_rows_and_their_view_change_together() {
            const [win, settings] = fitted("en", cut);
            const v = Kit.showing("en", "theme", false);
            v.rows = v.rows.slice(0, 1);
            settings.page = v;
            const reads = settings.reads;
            win.pageRows = En.settings.pageRows - 1;
            compare(win.rows, En.settings.pageRows - 1, "the new count");
            verify(settings.reads > reads, "the view read with it");
            compare(win.view.rows.map(r => r.key), ["theme"], "the hub's view for it");
        }

        // Edge 4: the cut window reads Arabic from the right, the rail stays on the left and every text stays inside.
        function test_arabic_flips_text_only_in_a_cut_window() {
            const [win] = fitted("ar", cut);
            const v = Fix.shown.ar.view;
            verify(v.rtl);
            const line = Kit.texts(win.contentItem, v.header)[0];
            compare(line.horizontalAlignment, Text.AlignRight);
            verify(!win.contentItem.LayoutMirroring.enabled);
            verify(Kit.box(win, control(win, v.rail[0].name)).x < win.width / 2, "the rail on the left");
            placed(win, "ar");
            slotted(win, "ar");
            fits(win, "ar");
        }
    }
}
