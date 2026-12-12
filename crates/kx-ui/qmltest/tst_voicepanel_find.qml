// The find row of Models and Compare over the hub's views (P13.5 design §5): its chips with the chosen one filled
// and checked, a chip's and the line's clicks, one click aiming the keys again at a line that holds them, chips that
// stay as views come, the hint, the caret while aimed, the no-match line naming the list's language, the chip row's
// pages with their count, Back and sound, each part in its place in Arabic too, and each page fitting with no scroll;
// Compare's picks on this PC and in the cloud with their ticks and count, Start dimmed with none ticked, and no find
// row while it records.
import QtQuick
import QtTest
import "../qml"
import "board.js" as Board
import "voicekit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as N

Item {
    id: root
    width: 200
    height: 100

    VoiceFit {
        name: "voicepanelfind"
        host: root

        // The pages that show the find row, which the fit test measures; Compare's with its download band too.
        readonly property var pages: ["findTyped", "findNone", "findHere", "findArabic", "findSix", "compareFind", "compareZero", "compareNone", "compareRecording", "compareText"]

        function langs_data() {
            return ["en", "fr", "ar"].map(t => ({ tag: t, t: t }));
        }
        // The find row's line.
        function line(box) {
            return one(box, "voice.line-find");
        }
        // Chip `i`, or null while it waits on another chip page.
        function chip(box, i) {
            return Kit.only(Board.all(box.contentItem, o => o.visible && o.Accessible.id === "voice.chip-" + i));
        }
        // The places of the chips shown now.
        function shownChips(box) {
            return box.view.sheet.find.chips.map((c, i) => i).filter(i => chip(box, i) !== null);
        }
        // `o`'s left edge in the panel.
        function xOf(o) {
            return o.mapToItem(null, 0, 0).x;
        }
        // The shown caret marks under `item`.
        function carets(item) {
            return Board.all(item, o => o.visible && o.caret === true);
        }
        // Hands the panel view `v`, as the hub's next view does.
        function turn(box, v) {
            box.view = v.panel;
            box.round = v.round;
            verify(waitForPolish(box), "laid out");
        }

        function test_the_chips_show_the_chosen_one_filled_and_checked_data() {
            return langs_data();
        }
        function test_the_chips_show_the_chosen_one_filled_and_checked(d) {
            const box = make("findHere", d.t);
            const f = box.view.sheet.find;
            const all = f.chips.map((c, i) => chip(box, i));
            compare(all.map(c => c.Accessible.name), f.chips.map(c => c.label), "All, This PC, then each service");
            compare(all.map(c => c.Accessible.checked), f.chips.map((c, i) => i === f.chip), "the chosen one reads checked");
            compare(all.map(c => c.Accessible.role), all.map(() => Accessible.RadioButton));
            verify(Qt.colorEqual(all[f.chip].color, N.lk.palette.pop_sel), "the chosen one is filled");
            const checks = all.map(c => Board.all(c, o => o.visible && o.icon === N.lk.icons.voice.panel.ticked).length);
            compare(checks, f.chips.map((c, i) => i === f.chip ? 1 : 0), "and checked, not only coloured");
            const group = Board.all(box.contentItem, o => o.visible && o.Accessible.role === Accessible.Grouping && o.Accessible.name === f.name);
            compare(group.length, 1, "readers hear the chips' group");
            box.visible = false;
        }

        function test_a_chip_click_and_a_click_on_the_line_send_their_acts_data() {
            return langs_data();
        }
        function test_a_chip_click_and_a_click_on_the_line_send_their_acts(d) {
            const box = make("findHere", d.t);
            mouseClick(chip(box, 1));
            mouseClick(chip(box, 0));
            mouseClick(line(box));
            const r = " " + box.round;
            compare(acts(box), ["act chip  1" + r, "act chip  0" + r, "act pick find 0" + r]);
            compare(line(box).Accessible.role, Accessible.EditableText, "readers hear a text box");
            compare(line(box).Accessible.name, box.view.sheet.find.hint);
            box.visible = false;
        }

        function test_one_click_aims_the_keys_again_at_a_line_that_still_holds_them_data() {
            return langs_data();
        }
        // The keys left for the target app while the line held them; a press aims them back, as the keyboard does.
        function test_one_click_aims_the_keys_again_at_a_line_that_still_holds_them(d) {
            const box = make("findTyped", d.t);
            box.aiming.connect(() => box.aimed = true);
            verify(!line(box).takes, "the keys aim elsewhere");
            mouseClick(line(box));
            verify(line(box).takes, "one click takes the letters");
            compare(acts(box), [], "the click only aims the keys");
            compare(box.ui.calls.filter(c => c === "tapped").length, 1, "with the key sound");
            mouseClick(line(box));
            compare(acts(box), ["act pick find " + line(box).drawn.length + " " + box.round], "the next click lets them go");
            const read = make("findTyped", d.t);
            read.aiming.connect(() => read.aimed = true);
            line(read).aim();
            verify(line(read).takes && acts(read).length === 0, "a reader's press does the same");
            const here = make("findHere", d.t);
            here.aiming.connect(() => here.aimed = true);
            mouseClick(line(here));
            compare(acts(here), ["act pick find 0 " + here.round], "a line not held asks for the letters at once");
            box.visible = read.visible = here.visible = false;
        }

        function test_a_chip_stays_the_same_item_as_new_views_come_data() {
            return langs_data();
        }
        // A new view with as many chips keeps each chip, so the chosen one's fill fades and hover stays.
        function test_a_chip_stays_the_same_item_as_new_views_come(d) {
            const box = make("findHere", d.t);
            const first = chip(box, 1);
            const v = Kit.view(d.t, "findHere");
            v.panel.sheet.find.chip = 1;
            v.panel.sheet.find.chips[1].label = "Zed";
            turn(box, v);
            verify(chip(box, 1) === first, "the same chip");
            verify(first.Accessible.checked && first.Accessible.name === "Zed", "it reads the new view");
            box.visible = false;
        }

        function test_the_hint_shows_while_empty_and_the_caret_while_aimed_data() {
            return langs_data();
        }
        function test_the_hint_shows_while_empty_and_the_caret_while_aimed(d) {
            const box = make("findHere", d.t);
            const f = box.view.sheet.find;
            compare(Kit.texts(line(box), f.hint).length, 1, "the hint");
            compare(carets(line(box)).length, 0, "no caret while not aimed");
            const typed = make("findTyped", d.t);
            const t = typed.view.sheet.find;
            compare(carets(line(typed)).length, 0, "the keyboard aims elsewhere");
            typed.aimed = true;
            verify(waitForPolish(typed), "laid out");
            const l = line(typed);
            verify(l.takes, "it takes the letters");
            compare(carets(l).length, 1, "its caret");
            compare([l.drawn, l.at, l.wrote], [t.said.text, t.caret, false]);
            const ar = make("findArabic", d.t);
            ar.aimed = true;
            verify(waitForPolish(ar), "laid out");
            verify(line(ar).wrote, "an Arabic search reads right to left, so the caret and arrows agree");
            box.visible = typed.visible = ar.visible = false;
        }

        function test_no_match_says_so_in_one_line_naming_the_language_data() {
            return langs_data();
        }
        function test_no_match_says_so_in_one_line_naming_the_language(d) {
            for (const [name, text] of [["findNone", "granite"], ["findArabic", "نموذج"]]) {
                const box = make(name, d.t);
                const none = box.view.sheet.find.none;
                const named = none.toLowerCase().indexOf(box.view.lang.name.toLowerCase()) >= 0;
                verify(none.indexOf(text) >= 0 && named, none);
                compare(heard(box.contentItem, none).length, 1, "one line where the rows would be");
                compare(rows(box).length, 0, "no row");
                box.visible = false;
            }
            const here = make("findHere", d.t);
            compare(heard(here.contentItem, here.view.sheet.find.none).length, 1, "a chip with no model says so");
            here.visible = false;
        }

        function test_the_chip_row_pages_when_its_chips_do_not_fit_data() {
            return langs_data();
        }
        function test_the_chip_row_pages_when_its_chips_do_not_fit(d) {
            const box = make("findSix", d.t);
            const f = box.view.sheet.find;
            const first = shownChips(box);
            verify(first.length < f.chips.length && first[0] === 0, "some chips wait on the next page");
            const [back, on] = [one(box, "voice.chip-back"), one(box, "voice.chip-on")];
            verify(!back.can && on.can, "Back dims on the first page");
            first.forEach(i => verify(xOf(chip(box, i)) + chip(box, i).width <= xOf(back), "chip " + i + " clears the pager"));
            const n = Kit.only(Board.all(box.contentItem, o => o.seek !== undefined && o.turned !== undefined)).pages.length;
            const count = at => heard(back.parent, box.ui.pageText(at, n)).length;
            compare(count(1), 1, "the count reads 1 of " + n);
            mouseClick(on);
            const next = shownChips(box);
            verify(next.length > 0 && next[0] === first[first.length - 1] + 1, "Next shows the following chips");
            compare(acts(box), [], "a chip page turns here, sending nothing");
            compare(count(2), 1, "2 of " + n);
            mouseClick(back);
            compare(shownChips(box), first, "Back shows page one again");
            verify(!back.can, "and dims there");
            compare(box.ui.calls.filter(c => c === "tapped").length, 2, "each turn sounds as a panel press");
            const v = Kit.view(d.t, "findSix");
            v.panel.sheet.find.chip = f.chips.length - 1;
            turn(box, v);
            verify(chip(box, f.chips.length - 1).Accessible.checked, "the page holding the chosen chip shows");
            verify(one(box, "voice.chip-back").can, "after the first page");
            box.visible = false;
        }

        function test_each_part_keeps_its_place_in_every_language_data() {
            return langs_data();
        }
        // The find row keeps its places in Arabic (ADR-0020): the line's icon starts it, and the chips run from All on.
        function test_each_part_keeps_its_place_in_every_language(d) {
            const box = make("findSix", d.t);
            const l = line(box);
            const icon = Kit.only(Board.all(l, o => o !== l && o.visible && o.icon === N.lk.icons.clip.search));
            verify(xOf(icon) < xOf(l) + l.width / 2, "the search icon starts the line");
            const shown = shownChips(box).map(i => xOf(chip(box, i)));
            compare(shown, shown.slice().sort((a, b) => a - b), "All first, then the rest in order");
            verify(shown[shown.length - 1] < xOf(one(box, "voice.chip-back")), "the pager after the chips");
            box.visible = false;
        }

        function test_each_find_page_fits_with_no_scroll_data() {
            const all = [];
            for (const t of ["en", "fr", "ar"])
                pages.forEach(n => all.push({ tag: n + " " + t, name: n, t: t }));
            return all;
        }
        function test_each_find_page_fits_with_no_scroll(d) {
            const box = make(d.name, d.t);
            keeps(box);
            uncut(box);
            box.visible = false;
        }

        function test_compare_ticks_its_picks_on_this_pc_and_in_the_cloud_and_counts_them_data() {
            return langs_data();
        }
        function test_compare_ticks_its_picks_on_this_pc_and_in_the_cloud_and_counts_them(d) {
            const box = make("compareFind", d.t);
            const s = box.view.sheet;
            const picks = s.picks.map((p, i) => one(box, "voice.row-" + i));
            compare(picks.map(p => p.Accessible.checked), s.picks.map(p => p.tick), "each tick as the hub has it");
            compare(picks.map(p => p.Accessible.role), picks.map(() => Accessible.CheckBox));
            compare(picks.map(p => marks(p).length), s.picks.map(p => p.service ? 1 : 0), "a cloud pick alone names its service");
            compare(marks(picks[3])[0].mark.text, s.picks[3].service);
            compare(heard(box.contentItem, box.view.line).length, 1, "the ticked count");
            verify(one(box, "voice.start").can, "Start with a tick");
            mouseClick(picks[1]);
            compare(acts(box), ["act row  1 " + box.round], "a local pick ticks by its place");
            box.visible = false;
        }

        function test_start_dims_and_stays_with_no_tick_data() {
            return langs_data();
        }
        function test_start_dims_and_stays_with_no_tick(d) {
            const box = make("compareZero", d.t);
            const start = one(box, "voice.start");
            verify(!start.can, "Start waits for a tick");
            compare(start.opacity, box.pn.off_share, "dimmed, never hidden");
            mouseClick(start);
            compare(acts(box), [], "it sends nothing");
            box.visible = false;
        }

        function test_while_compare_records_no_find_row_shows_over_its_planned_picks_data() {
            return langs_data();
        }
        function test_while_compare_records_no_find_row_shows_over_its_planned_picks(d) {
            const box = make("compareRecording", d.t);
            const s = box.view.sheet;
            compare(s.find, null, "the hub sends no find row");
            const findParts = Board.all(box.contentItem, o => o.visible && /^voice\.(line-find|chip-)/.test(String(o.Accessible.id)));
            compare(findParts.length, 0, "no search line and no chip");
            const picks = s.picks.map((p, i) => one(box, "voice.row-" + i));
            verify(picks.length > 0 && picks.every(p => p.Accessible.checked), "each planned pick, ticked");
            verify(one(box, "voice.cancel").can, "Cancel in place of Start");
            box.visible = false;
        }

        function test_compare_says_so_when_the_find_row_finds_no_model_data() {
            return langs_data();
        }
        function test_compare_says_so_when_the_find_row_finds_no_model(d) {
            const box = make("compareNone", d.t);
            const none = box.view.sheet.find.none;
            compare(heard(box.contentItem, none).length, 1, "one line where the picks would be");
            compare(Board.all(box.contentItem, o => o.visible && o.Accessible.role === Accessible.CheckBox).length, 0, "no pick");
            const said = heard(box.contentItem, none)[0], room = said.parent;
            const n = Math.ceil(box.per / box.lk.shape.voice.pick_across);
            const picks = n * box.pn.filter_px[0] * box.s + (n - 1) * box.pn.filter_gap_px * box.s;
            compare(room.height, Math.max(picks, said.height), "the room of a page of picks");
            compare(Math.round(said.y + said.height / 2), Math.round(room.height / 2), "the line centred in it");
            compare(said.horizontalAlignment, Text.AlignHCenter);
            box.visible = false;
        }
    }
}
