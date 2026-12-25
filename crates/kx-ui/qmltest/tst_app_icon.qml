// The app's own icon draws in Qt as `cargo xtask icons` draws it: keycaps, letters and gear in their own colours, and
// nothing in the gap or past a corner.
import QtQuick
import QtTest
import "../qml"
import "fixtures/assets.js" as Assets
import "fixtures/face.js" as Face
import "board.js" as Board
import "../../kx-theme/fixtures/look-native-light.js" as N

Rectangle {
    id: root
    width: 160
    height: 160
    // A ground no drawing holds, which shows where one is clear.
    color: "#00ff00"

    Image {
        id: art
        anchors.fill: parent
        sourceSize: Qt.size(width * test.ratio, height * test.ratio)
    }

    Component { id: markC; AppIcon {} }

    TestCase {
        id: test
        name: "app_icon"
        when: windowShown

        readonly property real ratio: root.Screen.devicePixelRatio
        // The drawings' colours, and the ground.
        readonly property var ink: ({ face: "#0063bf", x: "#ffffff", grey: "#e1e3e5", k: "#2e3133", gear: "#f2f3f4", hole: "#002b57", clear: "#00ff00" })

        // Any warning fails the test, a file Qt cannot draw among them.
        function init() {
            failOnWarning(/./);
        }

        // Spots of each drawing, in its own units of `side`, and the ink there.
        function test_each_drawing_keeps_its_own_colours_data() {
            const keys = [[34, 12, "grey"], [12, 18, "k"], [22.8, 35, "clear"], [60, 4, "clear"], [58, 38, "face"]];
            return [
                { tag: "full", side: 64, spots: keys.concat([[44, 41.7, "x"]]) },
                { tag: "gear", side: 64, spots: keys.concat([[38.7, 37.3, "x"], [52.4, 44, "gear"], [52.4, 52.4, "hole"]]) },
                { tag: "small", side: 80, spots: [[1, 1, "clear"], [70, 35, "face"], [40, 35, "x"]] },
                { tag: "gear_small", side: 80, spots: [[1, 1, "clear"], [60, 20, "face"], [27.5, 25, "x"], [53, 35, "gear"], [53, 53, "hole"]] }
            ];
        }
        function test_each_drawing_keeps_its_own_colours(row) {
            const file = N.lk.icons.app[row.tag] + "." + Assets.assets.ext;
            art.source = Assets.assets.art + "/" + file;
            tryCompare(art, "status", Image.Ready);
            waitForRendering(art);
            const shot = Board.grab(this, root, ratio);
            for (const [x, y, ink] of row.spots) {
                const at = v => Math.floor(v / row.side * root.width * ratio);
                fuzzyCompare(shot.pixel(at(x), at(y)), test.ink[ink], 3, `${file} at ${x}, ${y}: ${ink}`);
            }
        }

        // The part that shows it takes the small drawing below the tokens' size in real pixels, and Settings' with the
        // gear; it is drawn at its size, and readers skip it.
        function test_a_mark_takes_the_small_drawing_below_the_size_the_tokens_give() {
            const made = N.lk.icons.app;
            const res = { art: Assets.assets.art, ext: Assets.assets.ext };
            for (const gear of [false, true]) {
                for (const px of [made.small_below - 1, made.small_below, 48]) {
                    const mark = createTemporaryObject(markC, root, { lk: N.lk, res: res, px: px / ratio, gear: gear });
                    const [small, full] = gear ? [made.gear_small, made.gear] : [made.small, made.full];
                    const want = px < made.small_below ? small : full;
                    verify(mark.source.toString().endsWith("/" + want + "." + res.ext), `${px} px: ${mark.source}`);
                    tryCompare(mark, "status", Image.Ready);
                    compare([mark.width, mark.height], [px / ratio, px / ratio]);
                    verify(mark.Accessible.ignored, "readers skip it");
                }
            }
        }

        // The banner's icon grows with the keyboard: at each size it allows, the picture Qt makes has the very pixels
        // it shows in, within one pixel of the size asked.
        function test_a_mark_shows_the_very_pixels_its_picture_has() {
            const res = { art: Assets.assets.art, ext: Assets.assets.ext };
            const steps = Math.round((Face.sizeMax - Face.sizeMin) / Face.sizeStep);
            for (let i = 0; i <= steps; i++) {
                const s = Face.sizeMin + i * Face.sizeStep;
                const px = N.lk.shape.notice.icon_px * s;
                const mark = createTemporaryObject(markC, root, { lk: N.lk, res: res, px: px });
                tryCompare(mark, "status", Image.Ready);
                const [made, shown] = [mark.implicitWidth * ratio, mark.width * ratio];
                fuzzyCompare(shown, Math.round(made), 0.001, `shown and made at size ${s}`);
                verify(Math.abs(shown - px * ratio) <= 1, `${shown} px for ${px * ratio} at size ${s}`);
            }
        }
    }
}
