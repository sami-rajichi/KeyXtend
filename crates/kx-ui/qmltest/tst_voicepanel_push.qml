// A bar grown past its room, the last guard (owner: the panel stays put while a dictation runs): the panel hands the
// hub the keyboard's, the bar's and its own box and moves as the hub says, its size kept, never back until it is placed
// again; a keyboard change mid-dictation leaves it at the hub's spot, whichever window hears the change first.
import QtQuick
import QtTest

Item {
    id: root
    width: 200
    height: 100

    VoicePlaceCase {
        name: "voicepanel_push"
        host: root

        // The stand-in moves the panel just off the bar, above or below it, as the hub does with no gap.
        function test_a_bar_past_its_room_pushes_the_panel_off_it_data() {
            return [{ tag: "above", place: "above", spots: { above: { x: 100, y: 1000 } } }, { tag: "top", place: "top", spots: {} }];
        }
        function test_a_bar_past_its_room_pushes_the_panel_off_it(d) {
            const rig = open(true, "listening", { x: 120, y: 200, fit: 1 }, d);
            const [win, bar, voice, panel, pane] = [rig.win, rig.bar, rig.voice, rig.panel, rig.panel.pane];
            const [gap, above] = [win.lk.shape.panel.gap_px[0], d.place === "above"];
            // The hub's spot clear of the bar's room, and the panel's spot just off the bar as it is now.
            const top = Math.round(above ? bar.y + bar.height - bar.room.h - gap - pane.height : bar.y + bar.room.h + gap);
            const off = () => above ? bar.y - pane.height : bar.y + bar.height;
            voice.panelSpot = Object.assign(win.spots.physical(pane.x, top), { fit: 1 });
            panel.place(true);
            tryVerify(() => Math.abs(pane.y - top) <= 1, 2000, "at the hub's spot");
            const [home, size] = [pane.y, [pane.x, pane.width, pane.height, panel.fit]];
            const [tall, short] = [2 * bar.room.h, Math.floor(bar.room.h / 2)];
            bar.height = tall;
            tryVerify(() => settled(rig, tall) && Math.abs(pane.y - off()) <= 1, 2000, "off the bar");
            const ask = voice.offAsks[voice.offAsks.length - 1];
            compare(ask.over, JSON.parse(win.spots.beside(NaN)[0]), "the keyboard's box");
            compare(ask.bar.h, tall * win.spots.physical(bar.x, bar.y).dpr, "the bar's box as it is now");
            verify(above ? pane.y < home : pane.y > home, "moved");
            compare([pane.x, pane.width, pane.height, panel.fit], size, "its size and fit kept");
            const pushed = pane.y;
            bar.height = short;
            tryVerify(() => settled(rig, short), 2000, "the bar shrank");
            compare(pane.y, pushed, "never back as the bar shrinks");
            win.at = Qt.point(win.at.x + 10, win.at.y);
            tryCompare(pane, "y", home, 2000, "a keyboard move places it again");
            win.visible = false;
        }

        // Where the hub keeps it, at the work area's edge or the keyboard's, the panel stays, though the bar covers it.
        function test_where_the_hub_keeps_it_the_panel_stays() {
            const rig = open(true, "listening", { x: 120, y: 200, fit: 1 }, { place: "above", spots: { above: { x: 100, y: 1000 } } });
            const [bar, voice, pane] = [rig.bar, rig.voice, rig.panel.pane];
            voice.offAt = null;
            const [was, asks] = [pane.y, voice.offAsks.length];
            const tall = Math.ceil(bar.y + bar.height - pane.y);
            bar.height = tall;
            tryVerify(() => settled(rig, tall) && voice.offAsks.length > asks, 2000, "the hub was asked");
            compare(pane.y, was, "kept");
            rig.win.visible = false;
        }

        // The bar follows the keyboard after the panel hears it, and the hub's new spot covers only the bar's old box,
        // which must never push the panel; the keyboard sits low so every spot stays on the screen at both scales.
        function test_a_keyboard_move_or_hide_mid_dictation_leaves_the_panel_at_the_hubs_spot_data() {
            return [{ tag: "move" }, { tag: "hide" }];
        }
        function test_a_keyboard_move_or_hide_mid_dictation_leaves_the_panel_at_the_hubs_spot(d) {
            const at = { place: "above", follows: true, top: 450, spots: { above: { x: 0, y: 0 }, bottom: { x: 100, y: 1000 } } };
            const rig = open(true, "listening", { x: 120, y: 200, fit: 1 }, at);
            const [win, bar, voice, pane] = [rig.win, rig.bar, rig.voice, rig.panel.pane];
            const follow = () => bar.follow();
            win.atChanged.connect(follow);
            win.visibleChanged.connect(follow);
            const old = win.spots.physical(bar.x, bar.y);
            const spot = { x: old.x, y: Math.round(old.y + (bar.height / 2 - pane.height) * old.dpr), fit: 1 };
            voice.panelSpot = spot;
            verify(!!win.spots.screenOf(spot.x, spot.y, true) && spot.y + pane.height * old.dpr > old.y, "covers the bar's old box");
            const offs = voice.offAsks.length;
            if (d.tag === "move")
                win.at = Qt.point(win.at.x, win.at.y + bar.room.h);
            else
                win.visible = false;
            tryVerify(() => settled(rig), 2000, "the bar followed");
            const want = win.spots.logical(spot.x, spot.y).y;
            verify(bar.y >= want + pane.height, "clear of the bar's new box");
            tryVerify(() => Math.abs(pane.y - want) <= 1 && voice.offAsks.length > offs, 2000, "at the hub's spot");
            const ask = voice.offAsks[voice.offAsks.length - 1];
            compare(ask.bar.y, win.spots.physical(bar.x, bar.y).y, "asked with the bar's new box");
            fuzzyCompare(pane.y, want, 1, "never pushed by the bar's old box");
            win.atChanged.disconnect(follow);
            win.visibleChanged.disconnect(follow);
            win.visible = false;
        }
    }
}
