// A stand-in for the hub's Voice object: the view and level as the hub writes them, where the hub places the bar for
// each place and the Voice panel and moves the panel off a grown bar, and every click, sound, open and place ask QML
// sends.
import QtQuick

QtObject {
    // The view as the hub writes it, null before any; setting it sends `viewChanged`.
    property var page: null
    // The sound level, 0 to 1; setting it sends `levelChanged`.
    property real heard: 0
    // Where `barAt` puts the bar for each place, in physical pixels: above the keyboard and at the bottom by its bottom
    // edge, as the hub keeps that edge whatever the bar's height, at the top by its top-left. With the keyboard hidden
    // it goes to the bottom spot, as the hub puts it at the bottom centre of the main screen.
    property var spots: ({ above: { x: 300, y: 500 }, bottom: { x: 300, y: 900 }, top: { x: 300, y: 10 } })
    // With `follows` on, the above spot is `spots.above` from the keyboard's top-left corner, as the hub's follows it.
    property bool follows: false
    // Each `barAt` ask as `{over, w, h}`, and each call as `act kind id arg round`, `chime true|false` or `open`.
    property var asks: []
    // Where `barAt` last put the bar, `{x, y}` in physical pixels; null before any ask.
    property var barSpot: null
    // Where `panelAt` puts the Voice panel, `{x, y, fit}` in physical pixels, and each ask as `{over, bar, w, h}`, with
    // the bar's room as `{w, h}`.
    property var panelSpot: ({ x: 300, y: 100, fit: 1 })
    property var panelAsks: []
    // Where `panelOff` moves the panel, `{x, y}` or null to keep it; unset, just off the bar, as the hub with no gap.
    // Each ask as `{over, bar, pane}`, the boxes in physical pixels.
    property var offAt: undefined
    property var offAsks: []
    property var calls: []
    // How often QML read the level.
    property int reads: 0

    // A new view: read `view` again.
    signal viewChanged
    // A new level: read `level` again.
    signal levelChanged

    onPageChanged: viewChanged()
    onHeardChanged: levelChanged()

    function view() {
        return JSON.stringify(page);
    }
    function level() {
        reads++;
        return heard;
    }
    function act(kind, id, arg, round) {
        calls = calls.concat(["act " + kind + " " + id + " " + arg + " " + round]);
    }
    function chime(start) {
        calls = calls.concat(["chime " + start]);
    }
    function open() {
        calls = calls.concat(["open"]);
    }
    function barAt(over, w, h) {
        const box = JSON.parse(over);
        asks = asks.concat([{ over: box, w: w, h: h }]);
        const place = box && page ? page.place : "bottom";
        const at = spots[place];
        const spot = follows && box && place === "above" ? { x: box.x + at.x, y: box.y + at.y } : at;
        barSpot = place === "top" ? spot : { x: spot.x, y: spot.y - h };
        return JSON.stringify(barSpot);
    }
    function panelAt(over, barW, barH, w, h) {
        panelAsks = panelAsks.concat([{ over: JSON.parse(over), bar: { w: barW, h: barH }, w: w, h: h }]);
        return JSON.stringify(panelSpot);
    }
    function panelOff(over, bar, pane) {
        const [b, p] = [JSON.parse(bar), JSON.parse(pane)];
        offAsks = offAsks.concat([{ over: JSON.parse(over), bar: b, pane: p }]);
        if (offAt !== undefined)
            return JSON.stringify(offAt);
        const up = 2 * p.y + p.h <= 2 * b.y + b.h;
        const y = up ? b.y - p.h : b.y + b.h;
        const apart = b.x >= p.x + p.w || p.x >= b.x + b.w;
        return JSON.stringify(!apart && (up ? y < p.y : y > p.y) ? { x: p.x, y: y } : null);
    }
}
