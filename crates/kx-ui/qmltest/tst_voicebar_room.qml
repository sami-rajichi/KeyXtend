// The room the Voice panel keeps for the dictation bar (VoiceBarRoom): in every look, language and keyboard size it
// holds each of the bar's forms, a long text in either script under each hint too. Each look's line counts are the most
// its own warnings and hints take, and the room never changes with the keyboard's language.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "pointer.js" as Pointer
import "fixtures/face.js" as Face
import "fixtures/voice.js" as Voice
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D

Item {
    id: root
    width: 200
    height: 100

    readonly property var texts: ({ en: En, fr: Fr, ar: Ar })
    // The keyboard's S, M and L sizes, and each look by name.
    readonly property var sizes: Face.board.presets
    readonly property var looks: [["native", N.lk], ["et66", E.lk], ["dolch", D.lk]]
    // The bundled fonts, so ET66 and Dolch measure in their own fonts whichever suites ran before; Native draws in
    // Segoe UI here, which a probe found gives the same room as Segoe UI Variable.
    property var bundled: []

    Component { id: voiceC; FakeVoice {} }
    Component { id: barC; VoiceBar {} }

    TestCase {
        name: "voicebar_room"
        when: windowShown

        function initTestCase() {
            root.bundled = Board.loadFonts(root);
            tryVerify(() => Board.loaded(root.bundled), 5000, "the bundled fonts load");
        }
        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // A copy of the hub's view `name` in language `tag`, with `more` laid over it.
        function view(tag, name, more) {
            const copy = JSON.parse(JSON.stringify(Voice.views[tag][name]));
            return Object.assign(copy, more || {});
        }
        // A bar showing view `v` in language `tag`, look `lk` and keyboard size `s`, the real pointer passing through.
        function make(v, tag, lk, s) {
            const voice = createTemporaryObject(voiceC, root, { page: null });
            const bar = createTemporaryObject(barC, root, {
                voice: voice, lk: lk, res: Board.resOf(lk, root.texts[tag]), s: s, ar: tag === "ar",
                box: () => JSON.stringify({ x: 100, y: 600, w: 900, h: 300 }), logical: (x, y) => ({ x: x, y: y })
            });
            Pointer.through([bar]);
            voice.page = v;
            tryVerify(() => bar.visible, 2000, "it shows");
            verify(waitForPolish(bar), "laid out");
            return bar;
        }
        // Each view the bar shows in language `tag`, then a long English and a long Arabic text under each hint.
        function forms(tag) {
            const long = (src, n) => Object.assign(view(tag, "long").bar, {
                text: Voice.views[src].long.bar.text,
                hint: Voice.views[tag][n].bar.hint
            });
            const hints = ["stopped", "stoppedHere", "noFieldHere", "copyFailed", "password"];
            const each = src => hints.map(n => view(tag, "long", { bar: long(src, n) }));
            const under = [].concat(...["en", "ar"].map(each));
            const shown = Object.keys(Voice.views[tag]).map(n => view(tag, n)).filter(v => v.bar.state !== "hidden");
            return shown.concat(under);
        }
        // The lines the shown bar's warning and hint take, 0 for none.
        function lines(bar) {
            const warning = o => bar.warns && o.visible && o.text === bar.warning && o.lineCount !== undefined;
            const warn = Board.all(bar.contentItem, warning)[0];
            const note = Board.all(bar.contentItem, o => o.words !== undefined && o.hint !== undefined)[0];
            return [warn ? warn.lineCount : 0, note.visible && note.hint.visible ? note.hint.lineCount : 0];
        }

        function test_the_room_holds_each_form_and_no_more_data() {
            return root.looks.map(([n, lk]) => ({ tag: n, lk: lk }));
        }
        function test_the_room_holds_each_form_and_no_more(d) {
            const most = [0, 0];
            for (const t of ["en", "fr", "ar"]) {
                for (const s of root.sizes) {
                    const all = forms(t);
                    const bar = make(all[0], t, d.lk, s);
                    for (const v of all) {
                        bar.voice.page = v;
                        verify(waitForPolish(bar), "laid out");
                        const said = [t, s, v.bar.state, bar.tall, "in", bar.room.h].join(" ");
                        verify(Math.ceil(bar.span) <= bar.room.w && Math.ceil(bar.tall) <= bar.room.h, said);
                        lines(bar).forEach((n, i) => most[i] = Math.max(most[i], n));
                    }
                }
            }
            compare(most, d.lk.look.room_lines, "the look's counts are the most its warnings and hints take");
        }

        // The room is the same in every language, so a switch to or from Arabic never places the panel again.
        function test_the_room_is_the_same_in_every_language_data() {
            return root.looks.map(([n, lk]) => ({ tag: n, lk: lk }));
        }
        function test_the_room_is_the_same_in_every_language(d) {
            const rooms = ["en", "fr", "ar"].map(t => make(view(t, "listening"), t, d.lk, 1).room).map(r => [r.w, r.h]);
            compare(rooms[1], rooms[0], "French as English");
            compare(rooms[2], rooms[0], "Arabic as English");
        }
    }
}
