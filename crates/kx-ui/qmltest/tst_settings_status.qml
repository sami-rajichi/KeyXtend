// A feature's status words as its card changes: Settings' cards get their size after they are made and again with every
// new window size, and the words are always as wide as their card then allows, never as wide as they last were drawn.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "setkit.js" as Kit
import "fixtures/settingslists.js" as Lists
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-dark.js" as E

Item {
    id: root
    width: 200
    height: 100

    Component { id: listC; SetFeatures {} }

    SetCase {
        name: "settings_status"
        host: root

        // The cards of the features in language `tag` and look `lk`, `wide` units wide and in slots of `slot`.
        function made(tag, lk, wide, slot) {
            const rows = Kit.copy(Lists.views[tag].features.features);
            return createTemporaryObject(listC, root, { lk: lk, res: Board.resOf(lk, uis[tag]), ar: tag === "ar", rows: rows, width: wide, slot: slot });
        }
        // Each shown status of `list`: its words, their width and lines, and whether they are cut.
        function statuses(list) {
            const notes = list.rows.map(r => r.note).filter(n => !!n);
            const hits = Kit.all(list, o => o.visible && o.font !== undefined && notes.includes(o.text));
            compare(hits.map(o => o.text), notes, "every status shows");
            return hits.map(o => [o.text, o.width, o.lineCount, o.truncated].join(" | "));
        }

        function test_a_status_is_as_wide_as_its_card_allows_whatever_it_was_before_data() {
            return [N.lk, E.lk].reduce((all, l) => all.concat(Kit.langs.map(t => ({ tag: l.look.id + " " + t, t: t, lk: l }))), []);
        }
        function test_a_status_is_as_wide_as_its_card_allows_whatever_it_was_before(data) {
            const sh = data.lk.shape.settings;
            const [low, high] = [sh.page.slot_least_px, sh.page.slot_px[0]];
            const wides = [1, 0.8, 0.65, 0.5, 0.65, 0.8, 1].map(part => part * sh.least_px[0]);
            const fresh = {};
            for (const slot of [low, high])
                for (const wide of new Set(wides))
                    fresh[[wide, slot]] = statuses(made(data.t, data.lk, wide, slot));
            const list = made(data.t, data.lk, wides[0], 0);
            for (const slot of [low, high, low])
                for (const wide of wides) {
                    [list.slot, list.width] = [slot, wide];
                    compare(statuses(list), fresh[[wide, slot]], wide + " by " + slot);
                }
            const cut = [].concat(...Object.values(fresh)).filter(s => s.endsWith("1 | true"));
            verify(cut.length > 0, "one line that is cut, the case this test is for");
        }
    }
}
