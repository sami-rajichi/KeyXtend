// Stands in for the hub's Settings object: it serves the fixture's view, head names and title in one language, a place
// and size, and the slots a page holds, and records each call the window makes, with whether the window `win` still
// showed then.
import QtQuick
import "fixtures/settings.js" as Fix
import "fixtures/settingslooks.js" as Looks
import "fixtures/ui-en.js" as En

QtObject {
    // The language served, whether the view is null as before the desk, the view served in place of the fixture's (null
    // for the fixture's), the place as JSON, the window watched, and how long `waitMs` says a write waits.
    property string lang: "en"
    property bool bare: false
    property var page: null
    property string spotJson: "null"
    property var win: null
    property int wait: -1
    // Whether `fit` caps the slots a page holds at those that fit, as the hub does (off: the window's `pageRows`, or the
    // default with no window watched); each room the window sent, and how many times it read the view.
    property bool capped: false
    property var rooms: []
    property int reads: 0
    // Each call in order, and the last icon picture handed over.
    property var calls: []
    property var icon: null

    signal viewChanged
    signal openAsked

    function note(call) {
        calls = calls.concat([call]);
    }
    function shown(call) {
        note(call + (win && win.visible ? " shown" : ""));
    }
    // The view set, else the one the window shows, as the hub serves the same until something changes, else the
    // fixture's.
    function view() {
        reads++;
        return bare ? "null" : JSON.stringify(page || (win && win.view) || Fix.shown[lang].view);
    }
    // Each shipped theme's light and dark picture by id, as the hub hands them over, so a part it leaves out fails here.
    function looks() {
        return JSON.stringify(Looks.looks);
    }
    function head() {
        return JSON.stringify(Fix.shown[lang].head);
    }
    function title() {
        return Fix.shown[lang].title;
    }
    // The place served, at the size asked for unless `spotJson` gives one, as the hub answers both.
    function place(over, w, h) {
        note("place " + over + " " + Math.round(w) + " " + Math.round(h));
        const at = JSON.parse(spotJson);
        return JSON.stringify(at && Object.assign({ w: w, h: h }, at));
    }
    // The slots a page holds: those of their least height in `room`, as the hub counts them, when capped.
    function fit(room, band) {
        rooms = rooms.concat([room]);
        const most = win ? win.pageRows : En.settings.pageRows;
        if (!capped || !win)
            return most;
        const pg = win.sh.page;
        return Math.min(most, Math.max(1, Math.floor((room + pg.slot_px[1]) / (pg.slot_least_px + pg.slot_px[1]))));
    }
    function open() {
        note("open");
    }
    function close() {
        shown("close");
    }
    function minimised() {
        shown("minimised");
    }
    function moved(x, y) {
        note("moved " + Math.round(x) + " " + Math.round(y));
    }
    function act(kind, owner, key, arg) {
        note([kind, owner, key, arg].join(" "));
        return true;
    }
    function ask() {
        note("ask");
        openAsked();
    }
    function setIcon(title, picture) {
        note("icon " + title);
        icon = picture;
        return true;
    }
    function waitMs() {
        const w = wait;
        wait = -1;
        return w;
    }
    function apply() {
        note("apply");
    }
}
