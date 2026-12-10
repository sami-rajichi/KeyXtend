// The click-only note (P13): a key from `SetNames.keys` with no text field focused acts on nothing and shows the
// footer's click-only note, as readers hear the other notes, until the next click, a page or sub-page change or a
// close. A field's keys, other keys, a newer version's note and Arrange's Clear keep their own ways.
import QtQuick
import QtTest
import "fixtures/settings.js" as Fix
import "fixtures/settingslists.js" as Lists
import "fixtures/settingsparts.js" as Parts
import "setkit.js" as Kit

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_keys"
        host: root

        // The window in English showing view `v`, holding the keys, and its stand-in, once its taskbar icon, the last
        // call it makes alone, is drawn.
        function keyed(v) {
            const [win, settings] = opened("en");
            show(win, v);
            tryVerify(() => win.active, 2000, "Settings holds the keys");
            tryVerify(() => !!settings.icon, 2000, "the taskbar icon is drawn");
            return [win, settings];
        }
        // The footer in `win`.
        function foot(win) {
            return Kit.all(win.page, o => o.pager !== undefined && o.lead !== undefined)[0];
        }
        // Whether the footer of `win` shows the note `said` with icon `icon`, read by readers as a footer note.
        function shows(win, said, icon) {
            const f = foot(win);
            const words = Kit.texts(f, said).filter(o => o.Accessible.role === Accessible.StaticText);
            const marks = Kit.all(f, o => o.visible && o.icon === icon);
            return words.length === 1 && words[0].Accessible.name === said && marks.length === 1;
        }
        // Checks that `win`, showing view `v`, shows the click-only note when `on`, else the page's own note.
        function noted(win, v, on, at) {
            const s = win.lk.icons.settings;
            verify(shows(win, v.clickOnly, s.click_only) === on, at + ": the click-only note");
            verify(shows(win, v.note, v.noteIcon || s.applies) === !on, at + ": the page's note");
        }
        function test_each_key_of_the_list_shows_the_click_only_note_and_sends_nothing() {
            const v = Kit.copy(Fix.shown.en.view);
            const [win, settings] = keyed(v);
            const n = settings.calls.length;
            noted(win, v, false, "before a key");
            for (const k of names.keys) {
                keyClick(k);
                noted(win, v, true, "key " + k);
                compare(settings.calls.length, n, "key " + k + " sends nothing");
                // The page heading's corner, where no control takes the click.
                mouseClick(win.page, 1, 1);
                noted(win, v, false, "after a click");
            }
        }

        function test_a_click_on_a_control_ends_the_note_and_still_acts() {
            const v = Kit.copy(Fix.shown.en.view);
            const [win, settings] = keyed(v);
            keyClick(Qt.Key_Down);
            noted(win, v, true, "a key");
            const r = v.rail[2];
            mouseClick(control(win, r.name));
            compare(Kit.last(settings), Kit.said(names.acts.section, "", r.id, 0), "the click reached its button");
            noted(win, v, false, "after the click");
        }

        function test_a_page_change_ends_the_note_and_the_same_page_keeps_it() {
            const [one, two] = Kit.paged("en");
            const [win] = keyed(one);
            keyClick(Qt.Key_PageDown);
            show(win, Kit.copy(one));
            noted(win, one, true, "the same page drawn again");
            show(win, two);
            noted(win, two, false, "the next page");
            keyClick(Qt.Key_Escape);
            noted(win, two, true, "Esc on the next page");
            const other = Kit.showing("en", "key_apps", true);
            show(win, other);
            noted(win, other, false, "another section's Advanced page");
        }

        // The window is kept once made (ADR-0068), so a close, here the system's, ends the note and a reopen shows none.
        function test_a_close_ends_the_note() {
            const v = Kit.copy(Fix.shown.en.view);
            const [win] = keyed(v);
            keyClick(Qt.Key_Down);
            noted(win, v, true, "a key");
            win.close();
            tryVerify(() => !win.visible, 2000, "it hides");
            win.ask();
            tryVerify(() => win.visible, 2000, "it shows again");
            noted(win, v, false, "after the reopen");
        }

        // Keyboard parts differs from its section's first page by its sub-page alone, which ends the note.
        function test_a_sub_page_change_ends_the_note() {
            const main = Kit.copy(Fix.pages.en.find(v => v.section === "keyboard" && !v.advanced && v.page === 0));
            const parts = Kit.copy(Parts.views.en.parts);
            compare([parts.section, parts.advanced, parts.page], [main.section, main.advanced, main.page], "the same spot");
            const [win] = keyed(main);
            keyClick(Qt.Key_Up);
            noted(win, main, true, "a key");
            show(win, parts);
            verify(!win.keys.shown, "the sub-page ended it");
            compare(Kit.texts(foot(win), parts.clickOnly).length, 0, "no click-only note");
        }

        // On Arrange, Clear holds the note's place, so a key shows nothing there and Clear stays where it was.
        function test_on_arrange_a_key_shows_no_note_and_clear_keeps_its_place() {
            const v = Kit.copy(Parts.views.en.arrange);
            const [win, settings] = keyed(v);
            const clear = control(win, v.arrange.clear.name, Accessible.Button);
            const at = Kit.box(win, clear);
            const n = settings.calls.length;
            keyClick(Qt.Key_Down);
            verify(waitForPolish(win), "laid out");
            compare(Kit.texts(foot(win), v.clickOnly).length, 0, "no click-only note");
            verify(clear.visible, "Clear still shows");
            compare(Kit.box(win, clear), at, "in its place");
            compare(settings.calls.length, n, "the key sends nothing");
        }

        function test_a_key_outside_the_list_shows_nothing() {
            const v = Kit.copy(Fix.shown.en.view);
            const [win] = keyed(v);
            for (const k of [Qt.Key_A, Qt.Key_Space, Qt.Key_F1, Qt.Key_Backspace]) {
                keyClick(k);
                noted(win, v, false, "key " + k);
            }
        }

        function test_a_text_fields_keys_stay_its_own() {
            const typed = Kit.copy(Lists.views.en.typed);
            const [win] = keyed(typed);
            const field = Kit.all(win.page, o => o.visible && o.Accessible.role === Accessible.EditableText)[0];
            tryVerify(() => field.activeFocus, 2000, "the field holds the focus");
            for (const k of names.keys) {
                keyClick(k);
                verify(Kit.texts(foot(win), typed.clickOnly).length === 0, "key " + k);
            }
            const v = Kit.copy(Fix.shown.en.view);
            show(win, v);
            keyClick(Qt.Key_Left);
            noted(win, v, true, "the keys come back once the field goes");
        }

        // A newer version's note keeps its place, as the rows it explains cannot be clicked either.
        function test_a_newer_sections_note_keeps_its_place() {
            const v = Kit.caseView("en", "newer");
            const [win] = keyed(v);
            keyClick(Qt.Key_Return);
            verify(shows(win, v.note, win.lk.icons.settings.newer), "the newer version's note");
            verify(Kit.texts(foot(win), v.clickOnly).length === 0, "no click-only note");
        }
    }
}
