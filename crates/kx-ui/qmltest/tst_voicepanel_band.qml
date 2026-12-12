// The Models page's cloud band in a row's place (P13.5 design §5, mock-up cloudBand): in the slot after the last row,
// or the first slot of a last page of its own, in the note band's look with its button to the Cloud page, never over
// the list, and fitting its row in English, French and Arabic.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "voicekit.js" as Kit
import "fixtures/ui-en.js" as En
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    VoiceFit {
        name: "voicepanelband"
        host: root

        function langs_data() {
            return ["en", "fr", "ar"].map(t => ({ tag: t, t: t }));
        }
        // The band drawn in the list's rows.
        function cloudRow(box) {
            const hit = Kit.only(Board.all(box.contentItem, o => o.visible && o.lead !== undefined));
            verify(hit, "the band shows in the list");
            return hit;
        }
        // The list's row slots, top to bottom, filled or not.
        function slots(box) {
            const list = Kit.only(Board.all(box.contentItem, o => o.visible && o.Accessible.role === Accessible.List));
            return kids(list).filter(o => o.entry !== undefined);
        }
        // `o`'s top edge in the panel.
        function yOf(o) {
            return o.mapToItem(null, 0, 0).y;
        }

        function test_the_band_takes_the_slot_after_the_last_row_data() {
            return langs_data();
        }
        function test_the_band_takes_the_slot_after_the_last_row(d) {
            const box = make("bandOff", d.t);
            const s = box.view.sheet;
            const band = cloudRow(box);
            compare(heard(box.contentItem, s.band.text).length, 1, "readers hear it once");
            compare(box.bands.length, 0, "no band over the list");
            const listed = rows(box);
            compare(listed.length, s.rows.length, "the rows before it");
            const slot = slots(box)[s.rows.length];
            compare(yOf(band), yOf(slot), "the slot after the last row");
            verify(yOf(band) > yOf(listed[listed.length - 1]), "under the rows");
            compare(band.height, box.rowH, "a row's height");
            compare(band.radius, box.pn.row_px[3] * box.s, "a row's corners");
            verify(Qt.colorEqual(band.color, N.lk.palette.pop_hover), "the note band's fill");
            const icon = Board.all(band, o => o.parent === band && o.px !== undefined && o.icon === N.lk.icons.voice.panel.cloud.switch);
            compare(icon.length, 1, "the cloud icon");
            mouseClick(one(box, "voice.cloud", band));
            compare(acts(box), ["act open cloud 0 " + box.round], "its button opens the Cloud page");
            box.visible = false;
        }

        function test_alone_on_a_last_page_the_band_takes_the_first_slot_data() {
            return langs_data();
        }
        function test_alone_on_a_last_page_the_band_takes_the_first_slot(d) {
            const box = make("bandAlone", d.t);
            const band = cloudRow(box);
            compare(rows(box).length, 0, "no row on this page");
            compare(yOf(band), yOf(slots(box)[0]), "the first slot");
            compare(page(box).hole, "", "no line saying no model is here");
            compare(band.Accessible.name, box.view.sheet.band.text);
            box.visible = false;
        }

        function test_with_no_free_slot_the_band_never_draws_over_a_row_data() {
            return langs_data();
        }
        function test_with_no_free_slot_the_band_never_draws_over_a_row(d) {
            const v = Kit.view(d.t, "bandOff");
            const all = v.panel.sheet.rows;
            while (all.length < En.settings.pageRows)
                all.push(all[0]);
            const box = show(v, d.t);
            compare(rows(box).length, all.length, "a full page of rows");
            const bands = Board.all(box.contentItem, o => o.visible && o.lead !== undefined);
            compare(bands.length, 0, "no band over the rows");
            box.visible = false;
        }

        function test_each_band_page_fits_its_row_data() {
            const all = [];
            for (const t of ["en", "fr", "ar"])
                ["bandOff", "bandAlone"].forEach(n => all.push({ tag: n + " " + t, name: n, t: t }));
            return all;
        }
        function test_each_band_page_fits_its_row(d) {
            const box = make(d.name, d.t);
            const band = cloudRow(box);
            keeps(box);
            within(box, band, "the band");
            const flow = Kit.only(Board.all(band, o => o.visible && o.flow !== undefined));
            verify(flow.height <= band.height, "its line fits the row: " + flow.height + " of " + band.height);
            uncut(box);
            box.visible = false;
        }
    }
}
