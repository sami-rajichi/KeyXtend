// Stands in for the hub's Settings object: it serves the fixture's view, head names and title in one language and a
// place, and records each call the window makes, with whether the window `win` still showed then.
import QtQuick
import "fixtures/settings.js" as Fix
import "fixtures/settingslooks.js" as Looks

QtObject {
    // The language served, whether the view is null as before the desk, the view served in place of the fixture's (null
    // for the fixture's), the place as JSON, the window watched, and how long `waitMs` says a write waits.
    property string lang: "en"
    property bool bare: false
    property var page: null
    property string spotJson: "null"
    property var win: null
    property int wait: -1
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
    function view() {
        return bare ? "null" : JSON.stringify(page || Fix.shown[lang].view);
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
    function place(over, w, h) {
        note("place " + over + " " + Math.round(w) + " " + Math.round(h));
        return spotJson;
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
