// Translate's badge and tip on the selection strip over the stand-in Ui: aimed at a language, Translate
// wears its code in capitals on the badge's colours, past the plate's corner but inside the strip's window, its tip and
// its readers' description name the language in the keyboard's language, and the shown tip lifts itself; the plate
// keeps its size and padding; with none chosen, no badge shows and no tip repeats a word that shows.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "fixtures/face.js" as Face
import "fixtures/sel.js" as Sel
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-light-contrast.js" as H

Item {
    id: root
    width: 200
    height: 100

    readonly property real row: Face.board.keys.find(k => !k.side && k.kind === "char").h
    readonly property var uis: ({ en: En, fr: Fr, ar: Ar })
    // The titles the strips' tips lifted themselves by, oldest first.
    property var lifted: []

    Component { id: uiC; FakeUi {} }
    Component { id: stripC; SelChips {} }

    TestCase {
        name: "selchips_badge"
        when: windowShown

        function init() {
            failOnWarning(/./);
            root.lifted = [];
        }
        // A strip showing view `name` in language `tag`, in look `lk` (Native light by default), at size `s` (1).
        function make(tag, name, lk, s) {
            const look = lk || N.lk;
            const size = s || 1;
            const v = JSON.parse(JSON.stringify(Sel.views[tag][name]));
            const ui = createTemporaryObject(uiC, root, { selView: v });
            const strip = createTemporaryObject(stripC, root, {
                ui: ui, lk: look, res: Board.resOf(look, root.uis[tag]), s: size, row: root.row * size, ar: tag === "ar",
                clear: () => [], logical: (x, y) => ({ x: x, y: y }), lift: t => root.lifted.push(t), tips: ui.settings.tips
            });
            tryVerify(() => strip.visible, 2000, "it shows");
            verify(waitForPolish(strip), "laid out");
            return [strip, v];
        }
        // The keycap of chip `id`.
        function key(strip, id) {
            return Board.all(strip.contentItem, o => o.chip !== undefined && o.chip.id === id)[0];
        }
        // The plate's size and its padding around the keycaps, in whole units.
        function plate(strip, v) {
            const [first, last] = [key(strip, v.chips[0].id), key(strip, v.chips[v.chips.length - 1].id)];
            const a = first.mapToItem(strip.body, 0, 0);
            const b = last.mapToItem(strip.body, last.width, last.height);
            const r = Math.round;
            return [r(strip.body.width), r(strip.body.height), r(a.x), r(a.y), r(strip.body.width - b.x), r(strip.body.height - b.y)];
        }

        function test_the_plate_keeps_its_size_and_padding_and_the_badge_reaches_past_its_corner_data() {
            const rows = t => [1, 1.5].map(s => ({ tag: t + " at " + s, lang: t, s: s }));
            return ["en", "fr", "ar"].reduce((all, t) => all.concat(rows(t)), []);
        }
        function test_the_plate_keeps_its_size_and_padding_and_the_badge_reaches_past_its_corner(data) {
            const [plain, pv] = make(data.lang, "both", null, data.s);
            const want = plate(plain, pv);
            const pad = Math.round(N.lk.shape.chips.pad_px * data.s);
            for (const side of want.slice(2))
                verify(Math.abs(side - pad) <= 1, "even padding: " + want);
            const [strip, v] = make(data.lang, "aimed", null, data.s);
            compare(plate(strip, v), want, "the same plate with a target");
            const k = key(strip, v.chips.find(c => !!c.badge).id);
            const corner = k.badge.mapToItem(strip.body, k.badge.width, 0);
            verify(corner.x > strip.body.width && corner.y < 0, "past the plate's corner: " + corner);
            const inWin = k.badge.mapToItem(strip.contentItem, k.badge.width, 0);
            verify(inWin.y >= 0 && inWin.x <= strip.width, "inside the window: " + inWin);
        }

        function test_readers_hear_the_target_and_no_tip_repeats_a_word_that_shows() {
            const [strip, v] = make("en", "aimed");
            for (const c of v.chips)
                compare(key(strip, c.id).Accessible.description, c.badge ? c.tip : "", c.id);
            const [icons, iv] = make("en", "icons");
            for (const c of iv.chips) {
                compare(c.tip, c.word, "words hide, so the tip says it");
                compare(key(icons, c.id).Accessible.description, "", "the name says it already");
            }
        }

        function test_aimed_translate_wears_the_code_and_its_tip_names_the_language_data() {
            return ["en", "fr", "ar"].map(t => ({ tag: t }));
        }
        function test_aimed_translate_wears_the_code_and_its_tip_names_the_language(data) {
            const [strip, v] = make(data.tag, "aimed");
            const chip = v.chips.find(c => !!c.badge);
            compare(chip.badge, "AR", "the code in capitals");
            const k = key(strip, chip.id);
            verify(k.badge.visible, "the badge shows");
            compare(Board.all(k.badge, o => o.text === chip.badge).length, 1);
            verify(Qt.colorEqual(k.badge.color, N.lk.palette.badge_bg), "the badge's colours");
            const b = k.badge.mapToItem(strip.contentItem, 0, 0);
            verify(b.x >= 0 && b.y >= 0 && b.x + k.badge.width <= strip.width + 1, "inside the window");
            compare(v.chips.filter(c => !!c.badge).length, 1, "Translate alone");
            const tips = Board.tipOf(strip);
            mouseMove(k, k.width / 2, k.height / 2);
            tryVerify(() => tips.name === chip.tip, 2000, "the tip names it");
            verify(chip.tip !== chip.word && chip.tip.length > 0, "not the plain word");
            tryVerify(() => tips.visible, 2000, "it shows");
            compare(root.lifted, [tips.title], "and lifts itself alone, by its title");
        }

        function test_with_none_chosen_no_badge_shows_and_no_tip_repeats_the_word() {
            const [strip, v] = make("en", "both");
            for (const c of v.chips) {
                verify(!key(strip, c.id).badge.visible, c.id);
                compare(c.tip, "", c.id + ": its word shows");
            }
            compare(strip.over, 0, "no room past the corner");
            const tips = Board.tipOf(strip);
            const k = key(strip, Sel.views.en.aimed.chips.find(a => !!a.badge).id);
            mouseMove(k, k.width / 2, k.height / 2);
            compare(tips.at, null, "no tip waits");
        }

        function test_high_contrast_draws_the_badge_in_the_systems_colours() {
            const [strip, v] = make("en", "aimed", H.lk);
            const k = key(strip, v.chips.find(c => !!c.badge).id);
            verify(Qt.colorEqual(k.badge.color, H.lk.palette.badge_bg));
            const code = Board.all(k.badge, o => o.font !== undefined)[0];
            verify(Qt.colorEqual(code.color, H.lk.palette.badge_ink));
        }
    }
}
