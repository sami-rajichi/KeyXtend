// The About page (P14): its card shows the app's icon, name and version, with Look now where the copy looks for new
// versions, and the whole card then looks; each row has its tile and opens exactly its own page or folder, the licence
// only says its sentence, readers hear each by name in EN, FR and AR, and that a page did not open on its row, every
// theme draws its icons, a development build has a whole page too, and Arabic flips the words only.
import QtQuick
import QtTest
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-dark.js" as ND
import "../../kx-theme/fixtures/look-native-light-contrast.js" as H
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-et66-dark.js" as ED
import "../../kx-theme/fixtures/look-dolch-light.js" as D
import "../../kx-theme/fixtures/look-dolch-dark.js" as DD

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_about"
        host: root

        // The page's links, by their rows' keys.
        readonly property var links: ["maker", "website", "problems"]

        function langs() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // Page `n` of the About page in language `tag`, shown in `win`.
        function about(win, tag, n) {
            const v = Kit.about(tag, n);
            verify(v, tag + ": page " + n);
            show(win, v);
            return v;
        }
        // A development build's page in language `tag`, shown in `win`.
        function unreleased(win, tag) {
            const v = Kit.caseView(tag, "unreleased");
            show(win, v);
            return v;
        }
        // The card drawn in `win`.
        function cardOf(win) {
            const hits = Kit.all(win.page, o => o.visible && o.view !== undefined && o.look !== undefined && o.sh !== undefined);
            compare(hits.length, 1, "one card");
            return hits[0];
        }
        function act(r) {
            return Kit.said(names.acts.press, r.owner, r.key, 0);
        }

        function test_the_card_shows_the_name_the_version_and_look_now_data() {
            return langs();
        }
        // Both words of the card stand whole beside its icon, and its key is as high as the window's others.
        function test_the_card_shows_the_name_the_version_and_look_now(data) {
            const [win] = opened(data.tag);
            const v = about(win, data.tag, 0);
            const card = cardOf(win);
            verify(v.about.said.indexOf("1.0.0") >= 0, v.about.said);
            for (const said of [v.about.name, v.about.said])
                compare(Kit.texts(card, said).filter(o => !o.truncated).length, 1, said);
            const art = Kit.all(card, o => o.gear === false && o.drawing !== undefined);
            compare(art.length, 1, "the app's own drawing");
            tryCompare(art[0], "status", Image.Ready);
            const key = control(win, v.about.look.label, Accessible.Button);
            verify(key.height >= win.sh.lists.retry_px[0], "a key of " + key.height);
            verify(Kit.texts(key, v.about.look.label).length === 1, "with its word");
        }

        // The card is one slot, as a row, and a click anywhere on it looks, once.
        function test_a_click_anywhere_on_the_card_looks() {
            const [win, settings] = opened("en");
            const v = about(win, "en", 0);
            const card = cardOf(win);
            fuzzyCompare(card.height, win.page.slot, 1e-3);
            fuzzyCompare(card.width, rowOf(win, v.rows[0]).width, 1e-3);
            const want = Kit.said(names.acts.press, "news", "look_now", 0);
            for (const at of [Qt.point(4, 4), Qt.point(card.width / 2, card.height / 2), Qt.point(card.width - 20, card.height / 2)]) {
                const n = settings.calls.length;
                mouseClick(card, at.x, at.y);
                compare(settings.calls.slice(n), [want], at.x + " across");
            }
        }

        function test_each_row_asks_exactly_its_own_act() {
            const [win, settings] = opened("en");
            const seen = [];
            for (const n of [0, 1]) {
                const v = about(win, "en", n);
                for (const r of v.rows.filter(r => r.kind === names.kinds.button)) {
                    const from = settings.calls.length;
                    mouseClick(control(win, r.label, Accessible.Button));
                    compare(settings.calls.slice(from), [act(r)], r.key);
                    seen.push(r.key);
                }
            }
            compare(seen, links.concat(["parts"]));
        }

        function test_readers_hear_each_part_by_name_data() {
            return langs();
        }
        // The card is a group named after the app that tells its version, Look now a button with its gate id; a link is
        // one button that tells its address, and the licence a group that tells its sentence.
        function test_readers_hear_each_part_by_name(data) {
            const [win] = opened(data.tag);
            const v = about(win, data.tag, 0);
            const card = cardOf(win);
            compare([card.Accessible.role, card.Accessible.name, card.Accessible.description], [Accessible.Grouping, "KeyXtend", v.about.said]);
            const look = control(win, v.about.look.label, Accessible.Button);
            compare(look.Accessible.id, names.ids.row + ".news.look_now");
            compare(look.Accessible.description, v.about.look.hint);
            for (const key of links) {
                const r = Kit.row(v, key);
                const b = control(win, r.label, Accessible.Button);
                compare(b.Accessible.description, r.hint, key);
                compare(Kit.all(b, o => o !== b && heard(o)).length, 0, key + ": its keycap is skipped");
            }
            const last = about(win, data.tag, 1);
            const licence = Kit.row(last, "licence");
            const row = rowOf(win, licence);
            compare([row.Accessible.role, row.Accessible.name, row.Accessible.description], [Accessible.Grouping, licence.label, licence.hint]);
            verify(!row.Accessible.ignored);
            compare(Kit.all(row, o => heard(o)).length, 0, "nothing to press");
        }

        function test_readers_hear_on_its_row_that_a_page_did_not_open_data() {
            return langs();
        }
        // Its line shows the address alone, as the footer says what happened; readers hear it all on the row.
        function test_readers_hear_on_its_row_that_a_page_did_not_open(data) {
            const [win] = opened(data.tag);
            const v = Kit.caseView(data.tag, "missed");
            show(win, v);
            const r = Kit.row(v, "problems");
            verify(r.heard.indexOf(r.note) >= 0, "the sentence holds the address");
            compare(Kit.texts(rowOf(win, r).words, r.note).length, 1, "the line shows the address");
            compare(control(win, r.label, Accessible.Button).Accessible.description, r.heard);
        }

        function test_a_development_build_has_a_whole_page_data() {
            return langs();
        }
        // It says that no release was made of it, and has no key to look with, so its card asks nothing.
        function test_a_development_build_has_a_whole_page(data) {
            const [win, settings] = opened(data.tag);
            const v = unreleased(win, data.tag);
            const card = cardOf(win);
            verify(v.about.said !== Kit.about(data.tag, 0).about.said && v.about.said.indexOf("0.0.0") > 0, v.about.said);
            compare(Kit.all(card, o => heard(o)).length, 0, "no key");
            compare(v.rows.map(r => r.key), links.concat(["licence"]));
            const n = settings.calls.length;
            mouseClick(card);
            compare(settings.calls.length, n, "asks nothing");
            fits(win, "a development build");
        }

        // A row with no control leaves no gap for one: its words end where the card's do.
        function test_the_licence_reaches_the_cards_edge() {
            const [win] = opened("ar");
            const v = unreleased(win, "ar");
            const ends = [v.about.name, Kit.row(v, "licence").label].map(t => {
                const at = Kit.box(win, Kit.texts(win.page, t)[0]);
                return Math.round(at.x + at.w);
            });
            compare(ends[1], ends[0]);
        }

        // While a look runs, and while its feature is off, the card says so after the version; only the second is dim.
        function test_the_card_says_what_look_now_does() {
            const [win, settings] = opened("en");
            const v = about(win, "en", 0);
            v.about.said = "Version 1.0.0 · Looking…";
            show(win, Kit.copy(v));
            compare(Kit.texts(cardOf(win), v.about.said).length, 1);
            v.about.look.live = false;
            show(win, Kit.copy(v));
            dead(settings, control(win, v.about.look.label, Accessible.Button), "Look now");
            const n = settings.calls.length;
            mouseClick(cardOf(win), 4, 4);
            compare(settings.calls.length, n, "nor does the card");
        }

        function test_every_theme_draws_each_icon_data() {
            return [N, ND, H, E, ED, D, DD].map(l => ({ tag: l.lk.look.id + (l.lk.dark ? " dark" : " light") + (l.lk.contrast ? " contrast" : ""), lk: l.lk }));
        }
        function test_every_theme_draws_each_icon(data) {
            const [win] = opened("en", data.lk);
            for (const n of [0, 1])
                for (const r of about(win, "en", n).rows) {
                    const drawn = Kit.all(rowOf(win, r), o => o.visible && o.icon === r.icon && o.status !== undefined);
                    compare(drawn.length, 1, r.key + ": " + r.icon);
                    tryCompare(drawn[0], "status", Image.Ready);
                }
        }

        // The tiles, the app's icon and the keys keep their places; each text reads from its side, and the version, the
        // addresses and the maker's name stand as they are written.
        function test_arabic_flips_the_words_only() {
            const places = ["en", "ar"].map(tag => {
                const [win] = opened(tag);
                const v = about(win, tag, 0);
                const card = cardOf(win);
                const side = tag === "ar" ? Text.AlignRight : Text.AlignLeft;
                const said = [v.about.name, v.about.said].concat(...v.rows.map(r => [r.label, r.hint]));
                for (const t of said)
                    compare(Kit.texts(win.page, t)[0].horizontalAlignment, side, t);
                const art = Kit.all(card, o => o.gear === false)[0];
                const tiles = v.rows.map(r => Kit.all(rowOf(win, r), o => o.visible && o.icon === r.icon)[0]);
                return [art].concat(tiles).map(o => Math.round(Kit.box(win, o).x));
            });
            compare(places[1], places[0]);
            const hints = ["en", "ar"].map(t => Kit.about(t, 0).rows.filter(r => r.key !== "look" && r.key !== "problems").map(r => r.hint));
            compare(hints[1], hints[0], "addresses");
            verify(Kit.row(Kit.about("ar", 0), "maker").label.endsWith("Sami Rajichi"));
        }
    }
}
