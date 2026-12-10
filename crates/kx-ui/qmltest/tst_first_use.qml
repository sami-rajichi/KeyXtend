// P13 memory: the notice banner, the selection strip and the dictation bar wait for the hub's first state that shows
// each, then stay for the app's life. Each first shows only once made, over its shadow already shown, a notice that
// comes before the banner first shows still shows once, in order, and the first listening still chimes.
import QtQuick
import QtTest
import "../qml"
import "voicekit.js" as VKit
import "fixtures/sel.js" as Sel
import "fixtures/voice.js" as Voice

Item {
    id: root
    width: 200
    height: 100

    Component {
        id: appC
        App {
            ui: FakeUi {}
            keyboard: FakeKeyboard {}
            voice: FakeVoice {}
        }
    }
    // An app made again over a hub that still shows a strip and a listening bar.
    Component {
        id: againC
        App {
            ui: FakeUi {
                selView: JSON.parse(JSON.stringify(Sel.views.en.both))
            }
            keyboard: FakeKeyboard {}
            voice: FakeVoice {
                page: JSON.parse(JSON.stringify(Voice.views.en.listening))
            }
        }
    }
    // An app made again over a hub that still shows one notice and holds two more.
    Component {
        id: againNoticeC
        App {
            ui: FakeUi {
                retold: [{ id: 1, text: "Notice 1", retry: false }]
                notices: [{ id: 2, text: "Notice 2", retry: false }, { id: 3, text: "Notice 3", retry: false }]
            }
            keyboard: FakeKeyboard {}
            voice: FakeVoice {}
        }
    }
    Component { id: selNamesC; SelNames {} }
    Component { id: voiceNamesC; VoiceNames {} }

    TestCase {
        name: "first_use"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // The app over fresh stand-ins, once its keyboard shows.
        function make() {
            const app = createTemporaryObject(appC, root);
            tryVerify(() => app.face.visible, 2000, "the keyboard shows");
            return app;
        }
        function copy(v) {
            return JSON.parse(JSON.stringify(v));
        }
        function notice(id) {
            return { id: id, text: "Notice " + id, retry: false };
        }
        // What window `w` found at its first show: whether `held()` held and its shadow `glow` showed.
        function firstShow(w, glow, held) {
            const seen = [];
            w.visibleChanged.connect(() => {
                if (w.visible && seen.length === 0)
                    seen.push({ held: held(), shadow: glow.visible });
            });
            return seen;
        }

        function test_what_shows_a_window_is_read_in_one_place() {
            const [sel, voice] = [createTemporaryObject(selNamesC, root), createTemporaryObject(voiceNamesC, root)];
            verify(!sel.shows(null) && sel.shows(copy(Sel.views.en.both)), "a strip shows");
            verify(!voice.shows(null) && !voice.shows(copy(Voice.views.en.hidden)), "a hidden bar shows nothing");
            verify(voice.shows(copy(Voice.views.en.listening)) && voice.barShows(copy(Voice.views.en.listening)));
            const panel = VKit.view("en", "home");
            verify(voice.shows(panel) && voice.panelShows(panel) && !voice.barShows(panel), "a panel alone shows");
        }

        function test_none_is_made_at_start_nor_for_a_state_that_shows_none() {
            const app = make();
            verify(!app.noticeGlow && !app.notice, "no banner");
            verify(!app.strip, "no selection strip");
            verify(!app.dictation, "no dictation bar");
            app.ui.selChanged();
            app.voice.page = copy(Voice.views.en.hidden);
            verify(!app.strip && !app.dictation, "no strip nor a hidden bar makes either");
        }

        function test_the_first_notice_makes_the_banner_which_shows_over_its_shadow_and_stays() {
            const app = make();
            app.ui.notices = [notice(1)];
            app.ui.noticesWaiting();
            const [glow, note] = [app.noticeGlow, app.notice];
            verify(!!glow && note === glow.notice, "made");
            verify(!note.visible, "not shown while it is made");
            const seen = firstShow(note, glow, () => app.notice === note);
            tryVerify(() => note.visible, 2000, "it shows");
            compare(seen, [{ held: true, shadow: true }], "the app holds it and its shadow shows first");
            note.answer(false);
            app.ui.notices = [notice(2)];
            app.ui.noticesWaiting();
            verify(app.noticeGlow === glow, "the next notice finds the same banner");
            tryVerify(() => note.visible && note.shown.id === 2, 2000, "and shows");
        }

        function test_notices_that_come_before_the_banner_first_shows_show_once_in_order() {
            const app = make();
            app.ui.notices = [notice(1)];
            app.ui.noticesWaiting();
            app.ui.notices = [notice(2), notice(3)];
            app.ui.noticesWaiting();
            const note = app.notice;
            tryVerify(() => note.visible, 2000, "the banner shows");
            compare(note.queue.map(n => n.id), [1, 2, 3], "each once, oldest first");
            for (const id of [1, 2, 3]) {
                compare(note.shown.id, id);
                note.answer(false);
            }
            verify(!note.visible, "none twice");
            compare(app.ui.calls.filter(c => c.startsWith("dismiss")), ["dismiss 1", "dismiss 2", "dismiss 3"]);
        }

        function test_the_first_strip_makes_the_selection_strip_which_shows_over_its_shadow_and_stays() {
            const app = make();
            app.ui.selView = copy(Sel.views.en.both);
            const sel = app.strip;
            verify(!!sel, "made");
            verify(!sel.chips.visible, "not shown while it is made");
            const seen = firstShow(sel.chips, sel, () => app.strip === sel);
            tryVerify(() => sel.chips.visible, 2000, "it shows");
            compare(seen, [{ held: true, shadow: true }], "the app holds it and its shadow shows first");
            app.ui.selView = null;
            verify(!sel.chips.visible && !sel.visible, "the strip goes with its shadow");
            app.ui.selView = Object.assign(copy(Sel.views.en.both), { round: Sel.views.en.both.round + 1 });
            verify(app.strip === sel, "the next strip finds the same window");
            tryVerify(() => sel.chips.visible, 2000, "and shows");
        }

        function test_the_first_bar_makes_the_dictation_bar_which_chimes_and_shows_over_its_shadow_and_stays() {
            const app = make();
            app.voice.page = copy(Voice.views.en.hidden);
            app.voice.page = copy(Voice.views.en.listening);
            const d = app.dictation;
            verify(!!d, "made");
            verify(!d.bar.visible, "not shown while it is made");
            const seen = firstShow(d.bar, d, () => app.dictation === d);
            tryVerify(() => d.bar.visible, 2000, "it shows");
            compare(seen, [{ held: true, shadow: true }], "the app holds it and its shadow shows first");
            compare(app.voice.calls.filter(c => c.startsWith("chime")), ["chime true"], "it starts from the view before");
            app.voice.page = copy(Voice.views.en.hidden);
            verify(!d.bar.visible && !d.visible, "the bar goes with its shadow");
            verify(app.dictation === d, "and stays made");
        }

        function test_a_first_voice_panel_makes_the_dictation_bar_with_its_panel() {
            const app = make();
            app.voice.page = VKit.view("en", "home");
            verify(!!app.dictation, "made");
            tryVerify(() => !!app.dictation.panel && app.dictation.panel.pane.visible, 2000, "the Voice panel shows");
            verify(!app.dictation.bar.visible, "with no bar");
        }

        // A root made again while each still shows, as after a lost graphics device, makes and shows them at once.
        function test_a_root_made_again_shows_the_strip_and_bar_still_shown() {
            const app = createTemporaryObject(againC, root);
            verify(!!app.strip && !!app.dictation, "made with the root");
            tryVerify(() => app.strip.chips.visible && app.dictation.bar.visible, 2000, "both show");
        }

        // A root made again with a notice still shown and two waiting makes its banner at the hub's wake (the hub wakes a
        // new Ui object while any is held), which shows the shown one first, then the others, each once.
        function test_a_banner_made_again_shows_the_shown_notice_then_those_waiting_once_each() {
            const app = createTemporaryObject(againNoticeC, root);
            tryVerify(() => app.face.visible, 2000, "the keyboard shows");
            verify(!app.noticeGlow, "none before the hub's wake");
            app.ui.noticesWaiting();
            const note = app.notice;
            tryVerify(() => !!note && note.visible, 2000, "the banner shows");
            compare(note.queue.map(n => n.id), [1, 2, 3], "the shown one first, each once");
            for (const id of [1, 2, 3]) {
                compare(note.shown.id, id);
                note.answer(false);
            }
            verify(!note.visible, "none twice");
            compare(app.ui.calls.filter(c => c.startsWith("dismiss")), ["dismiss 1", "dismiss 2", "dismiss 3"]);
        }
    }
}
