// Where the Voice panel goes and how it stays (owner: it stays put while a dictation runs): it opens where the hub puts
// it by the keyboard and the bar's room, never takes focus and is paged by the scroll pad; the bar showing, growing or
// hiding never moves it, and a keyboard change, a new bar place or a new display scale places it again.
import QtQuick
import QtTest
import "board.js" as Board
import "fixtures/voice.js" as Voice

Item {
    id: root
    width: 200
    height: 100

    VoicePlaceCase {
        name: "voicepanel_place"
        host: root

        // The hub places it (hub/voice/place.rs): the panel hands it the keyboard's box and the bar's room, its widest
        // and tallest, and takes its spot and fit; a keyboard move places it again.
        function test_the_panel_opens_where_the_hub_puts_it_by_the_bar_and_the_keyboard() {
            const rig = open(true, "text", { x: 120, y: 200, fit: 0.9 });
            const [win, bar, voice, panel] = [rig.win, rig.bar, rig.voice, rig.panel];
            const ask = asked(voice);
            compare(ask.over, JSON.parse(win.spots.beside(NaN)[0]), "the keyboard's box");
            compare(ask.bar, { w: bar.room.w, h: bar.room.h }, "the bar's room, not its box");
            compare(ask.w, panel.wide * win.s, "its full width");
            const at = win.spots.logical(120, 200);
            // A window sits on whole logical pixels, so its spot may round down by one.
            fuzzyCompare(panel.pane.x, at.x, 1, "at the hub's spot, across");
            fuzzyCompare(panel.pane.y, at.y, 1, "at the hub's spot, down");
            compare(panel.fit, 0.9, "at the hub's fit");
            verify(panel.pane.flags & Qt.WindowDoesNotAcceptFocus, "never takes focus");
            compare(panel.transientParent, null, "it stays while the keyboard hides");
            tryVerify(() => panel.pane.paged, 2000, "the scroll pad pages it");
            const asks = voice.panelAsks.length;
            win.at = Qt.point(win.at.x + 10, win.at.y);
            verify(voice.panelAsks.length > asks, "placed again as the keyboard moves");
            win.visible = false;
        }

        // A dictation shows the bar, adds its warning line, grows it to its text and hides it: the panel never moves.
        function test_a_dictation_keeps_the_panels_size_and_place() {
            const rig = open(true, "hidden", { x: 120, y: 200, fit: 0.9 });
            const [was, asks] = [held(rig.panel), rig.voice.panelAsks.length];
            for (const name of ["listening", "transcribing", "text", "cloudWarned", "cloudWarnedTranscribing", "long", "stopped"])
                keeps(rig, name, was, asks);
            rig.win.visible = false;
        }

        function test_the_bar_hiding_keeps_the_panel_where_it_is() {
            const rig = open(true, "text", { x: 120, y: 200, fit: 0.9 });
            keeps(rig, "hidden", held(rig.panel), rig.voice.panelAsks.length);
            rig.win.visible = false;
        }

        // Edge 6: with the keyboard hidden the hub puts the panel by the bar's own spot, where a dictation keeps it;
        // the keyboard showing places it again.
        function test_with_the_keyboard_hidden_the_panel_stays_by_the_bars_spot() {
            const rig = open(false, "hidden", { x: 120, y: 600, fit: 1 });
            const [bar, voice] = [rig.bar, rig.voice];
            compare(asked(voice).over, null, "no keyboard");
            compare(asked(voice).bar, { w: bar.room.w, h: bar.room.h }, "the bar's room");
            const [was, asks] = [held(rig.panel), voice.panelAsks.length];
            for (const name of ["listening", "text", "hidden"])
                keeps(rig, name, was, asks);
            showKeyboard(rig.win, kbTop);
            verify(asked(voice).over !== null, "placed again by the keyboard as it shows");
            rig.win.visible = false;
        }

        // The bar's place, set on the Options page, moves its room, so the panel is placed again; a view at the same
        // place asks nothing more.
        function test_a_new_bar_place_places_the_panel_again() {
            const rig = open(true, "listening", { x: 120, y: 200, fit: 1 });
            const voice = rig.voice;
            const asks = voice.panelAsks.length;
            const at = (name, place) => Object.assign(JSON.parse(JSON.stringify(Voice.views.en[name])), { place: place });
            voice.page = at("listening", "top");
            tryVerify(() => voice.panelAsks.length > asks, 2000, "placed again by the new place");
            const now = voice.panelAsks.length;
            voice.page = at("transcribing", "top");
            tryCompare(rig.bar, "mode", "transcribing", 2000, "the next view read");
            tryVerify(() => settled(rig), 2000, "the bar placed");
            compare(voice.panelAsks.length, now, "the same place asks nothing");
            rig.win.visible = false;
        }

        // The keyboard turning to Arabic keeps the bar's room, so the hub is not asked again.
        function test_a_language_switch_never_places_it_again() {
            const rig = open(true, "listening", { x: 120, y: 200, fit: 1 });
            const [bar, asks] = [rig.bar, rig.voice.panelAsks.length];
            bar.res = Object.assign({}, bar.res, { fam: Object.assign({}, bar.res.fam, { ui: bar.res.fam.arabic }) });
            bar.ar = true;
            verify(waitForPolish(bar), "laid out");
            waitForRendering(bar.contentItem);
            compare(rig.voice.panelAsks.length, asks, "never placed again");
            rig.win.visible = false;
        }

        // Edge 8: a new display scale places it again, as the hub's spot is in the old Qt units.
        function test_a_display_scale_change_places_it_again() {
            const rig = open(true, "listening", { x: 120, y: 200, fit: 1 });
            const asks = rig.voice.panelAsks.length;
            const scale = Board.all(rig.panel.pane.contentItem, o => o.ratio !== undefined && o.turn !== undefined)[0];
            scale.ratio = scale.ratio * 2;
            tryVerify(() => rig.voice.panelAsks.length > asks, 2000, "the hub is asked again");
            rig.win.visible = false;
        }
    }
}
