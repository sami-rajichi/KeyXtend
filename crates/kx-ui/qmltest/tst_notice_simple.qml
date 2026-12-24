// The simple way's note over the stand-in Ui (P14): an installed copy's and a portable one's texts, in each language,
// fit the narrowest banner uncut beside Got it and Don't show again, Got it first and main; Arabic flips text only;
// Got it answers Yes and Don't show again No, and the hub turns the note off. The first start's question about new
// versions, a longer text, fits there too.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    readonly property var uis: ({ en: En, fr: Fr, ar: Ar })
    readonly property var ways: ["notice.simple-installed", "notice.simple-portable"]
    readonly property string look: "notice.news-ask"
    readonly property point at: Qt.point(20, 30)

    Component { id: uiC; FakeUi {} }
    Component { id: noteC; Notice {} }

    TestCase {
        name: "notice_simple"
        when: windowShown

        function init() {
            failOnWarning(/./);
        }
        // Note `key` as the hub asks it in language `tag`.
        function note(tag, key) {
            const t = root.uis[tag].texts;
            const [yes, no] = key === root.look ? ["button.yes", "button.no"] : ["button.got-it", "button.no-more"];
            return { id: 1, text: t[key], retry: false, ask: { yes: t[yes], no: t[no], picks: [] } };
        }
        // The banner over a stand-in Ui holding note `key` in language `tag`, as narrow as the panel.
        function make(tag, key) {
            const ui = createTemporaryObject(uiC, root, { notices: [note(tag, key)] });
            const banner = createTemporaryObject(noteC, root, {
                ui: ui, lk: N.lk, res: Board.resOf(N.lk, root.uis[tag]), s: 1, widest: N.lk.shape.panel.width_px,
                spot: (w, h) => root.at
            });
            tryVerify(() => banner.visible, 2000, "it shows");
            verify(waitForPolish(banner), "laid out");
            return banner;
        }
        // The banner's buttons, left to right.
        function buttons(banner) {
            const all = Board.all(banner.contentItem, o => o.visible && o.Accessible.role === Accessible.Button);
            return all.sort((a, b) => a.mapToItem(null, 0, 0).x - b.mapToItem(null, 0, 0).x);
        }
        function rows(keys) {
            const each = tag => keys.map(key => ({ tag: tag + " " + key, lang: tag, key: key }));
            return ["en", "fr", "ar"].reduce((all, tag) => all.concat(each(tag)), []);
        }

        function test_each_note_offers_got_it_first_then_dont_show_again_data() {
            return rows(root.ways);
        }
        function test_each_note_offers_got_it_first_then_dont_show_again(data) {
            const asked = note(data.lang, data.key);
            verify(asked.text && asked.text !== data.key, "the fixture holds its text");
            const bs = buttons(make(data.lang, data.key));
            compare(bs.map(b => b.Accessible.name), [asked.ask.yes, asked.ask.no], "Got it left of Don't show again");
            verify(bs[0].main && !bs[1].main, "Got it is the main button");
        }

        function test_no_text_is_cut_at_the_narrowest_banner_data() {
            return rows(root.ways.concat(root.look));
        }
        function test_no_text_is_cut_at_the_narrowest_banner(data) {
            const banner = make(data.lang, data.key);
            verify(banner.width <= banner.widest + 1, "within the widest width: " + banner.width);
            const said = Board.all(banner.contentItem, o => o.visible && o.font !== undefined && !!o.text);
            compare(said.filter(o => o.truncated || o.contentWidth > o.width + 1).map(o => o.text), [], "none cut");
            const out = o => {
                const p = o.mapToItem(banner.contentItem, 0, 0);
                return p.x < 0 || p.y < 0 || p.x + o.width > banner.width + 1 || p.y + o.height > banner.height + 1;
            };
            compare(said.filter(out).map(o => o.text), [], "inside the banner");
            const words = Board.all(banner.contentItem, o => o.visible && o.text === banner.shown.text && o.wrapMode !== undefined)[0];
            const left = Math.min(...buttons(banner).map(b => b.mapToItem(banner.contentItem, 0, 0).x));
            verify(words.mapToItem(banner.contentItem, words.width, 0).x <= left, "the words end before the buttons");
            verify(words.width >= banner.width / 3, "the words keep a third of the banner: " + words.width);
            const rtl = root.uis[data.lang].lang.rtl;
            compare(words.effectiveHorizontalAlignment, rtl ? Text.AlignRight : Text.AlignLeft, "Arabic reads right to left");
        }

        function test_got_it_answers_yes_and_dont_show_again_answers_no() {
            let banner = make("en", root.ways[0]);
            mouseClick(buttons(banner)[0]);
            compare(banner.ui.calls, ["answer 1 true"]);
            verify(!banner.visible, "the note closes");
            banner = make("ar", root.ways[1]);
            mouseClick(buttons(banner)[1]);
            compare(banner.ui.calls, ["answer 1 false"]);
            verify(!banner.visible, "the note closes");
        }
    }
}
