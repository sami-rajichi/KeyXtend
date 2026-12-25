// The well of a number in each language and look, in the bundled fonts: no mark of its words touches the well's line,
// or lies on it where Core Text draws, and in English and French it keeps the height that the theme gives it.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "fonts.js" as Fonts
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

        // The most a colour may be off its ground, of 1, for no eye to see it: the end of a soft edge.
        readonly property real unseen: 0.02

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
        // How far the words of `well` draw from its upper and its lower edge, in px, with the faintest edge of a mark one can see.
        function air(well) {
            const k = Screen.devicePixelRatio;
            const words = well.children[0];
            const shot = Board.grab(this, root, k);
            words.opacity = 0;
            const bare = Board.grab(this, root, k);
            const [left, right] = [0, words.width].map(x => Math.round(words.mapToItem(root, x, 0).x * k));
            const off = (p, q) => Math.max(...["r", "g", "b"].map(c => Math.abs(p[c] - q[c])));
            const drawn = y => {
                for (let x = left; x < right; x++)
                    if (off(shot.pixel(x, y), bare.pixel(x, y)) > unseen)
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
            const near = gap => Fonts.coreText() ? gap < line : gap <= line;
            const wrong = [];
            for (const r of all) {
                const [st, well] = stepper(data.t, data.lk, r);
                const words = well.children[0];
                const middle = Math.abs(words.y - (least - words.height) / 2) < 1;
                const kept = data.t === "ar" ? well.height >= least : well.height === least && middle;
                const gaps = air(well);
                if (!kept || near(Math.min(...gaps)))
                    wrong.push([r.key, r.range, well.height, words.y, gaps].join(" "));
                st.destroy();
            }
            compare(wrong, [], "inside the well's line, and as high as before in English and French");
        }
        // FreeType measures ink in whole pixels, DirectWrite and Core Text to a part of one: wherever it starts and
        // ends, a pixel beside the line stays clear, and the words leave the middle and the well grows only for that.
        function test_ink_measured_to_a_part_of_a_pixel_keeps_off_the_line() {
            const lk = E.lk;
            const [, least, , room] = lk.shape.settings.controls.well_px;
            const line = lk.shape.line.px;
            const [st] = stepper("ar", lk, numbers("ar")[0]);
            const wrong = [];
            for (const tall of [19, 38, 44])
                for (let top = 0; top < 8; top += 0.09)
                    for (let bottom = tall - 6; bottom < tall + 4; bottom += 0.11) {
                        const [high, y] = st.seat(top, bottom, tall);
                        const gaps = [Math.floor(y + top), high - Math.ceil(y + bottom)];
                        const [close, wide] = [Math.min(...gaps), Math.max(...gaps)];
                        const middle = high === least && y === Math.floor((high - tall) / 2);
                        if (close <= line || !middle && (close !== room || high > least && wide !== room))
                            wrong.push([top.toFixed(2), bottom.toFixed(2), tall, "in", high, "at", y, gaps].join(" "));
                    }
            compare(wrong.slice(0, 5), [], "of " + wrong.length);
        }
    }
}
