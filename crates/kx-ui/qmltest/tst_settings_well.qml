// The well of a number in each language and look, in the bundled fonts: no mark of its words touches the well's line,
// and where the words stay inside as in English and French it keeps the height that the theme gives it.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-dark.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D

Item {
    id: root
    width: 400
    height: 100

    Component { id: stepC; SetStepper { anchors.centerIn: parent } }

    SetCase {
        name: "settings-well"
        host: root

        // The stepper of row view `r` in language `t` and look `lk`, and its well.
        function stepper(t, lk, r) {
            const res = Board.resOf(lk, uis[t]);
            const st = createTemporaryObject(stepC, root, { lk: lk, res: res, row: r, can: true, ar: t === "ar" });
            verify(waitForItemPolished(st), "laid out");
            return [st, Kit.all(st, o => heard(o, Accessible.StaticText) && o.Accessible.name === r.label)[0]];
        }
        // The rows with a stepper in language `t`, one for each pair of words it shows whatever the numbers.
        function numbers(t) {
            const seen = {};
            for (const v of Kit.lists(t))
                for (const r of v.rows.filter(r => !!r.steps))
                    seen[[r.value, r.range].join("|").replace(/\d+/g, "0")] = r;
            return Object.keys(seen).map(k => seen[k]);
        }
        // How far the words of `well` draw from its upper and its lower edge, in px, with the faintest edge of a mark.
        function air(well) {
            const k = Screen.devicePixelRatio;
            const words = well.children[0];
            const shot = Board.grab(this, root, k);
            words.opacity = 0;
            const bare = Board.grab(this, root, k);
            const [left, right] = [0, words.width].map(x => Math.round(words.mapToItem(root, x, 0).x * k));
            const drawn = y => {
                for (let x = left; x < right; x++)
                    if (!Qt.colorEqual(shot.pixel(x, y), bare.pixel(x, y)))
                        return true;
                return false;
            };
            let [first, last] = [0, shot.height - 1];
            while (!drawn(first))
                first++;
            while (!drawn(last))
                last--;
            const top = well.mapToItem(root, 0, 0).y;
            return [first / k - top, top + well.height - (last + 1) / k];
        }
        function test_words_stay_inside_data() {
            const looks = [N.lk, E.lk, D.lk];
            const row = (lk, t) => ({ tag: [lk.look.id, t].join(" "), lk: lk, t: t });
            return [].concat(...looks.map(lk => Kit.langs.map(t => row(lk, t))));
        }
        function test_words_stay_inside(data) {
            const all = numbers(data.t);
            verify(all.length > 0, "numbers to look at");
            const [line, least] = [data.lk.shape.line.px, data.lk.shape.settings.controls.well_px[1]];
            const wrong = [];
            for (const r of all) {
                const [st, well] = stepper(data.t, data.lk, r);
                const words = well.children[0];
                const middle = Math.abs(words.y - (least - words.height) / 2) < 1;
                const kept = data.t === "ar" ? well.height >= least : well.height === least && middle;
                const gaps = air(well);
                if (!kept || Math.min(...gaps) <= line)
                    wrong.push([r.key, r.range, well.height, words.y, gaps].join(" "));
                st.destroy();
            }
            compare(wrong, [], "inside the well's line, and as high as before in English and French");
        }
    }
}
