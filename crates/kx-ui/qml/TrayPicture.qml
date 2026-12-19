// Draws the tray icon's picture in the theme (a badge in the badge colours with the keyboard glyph) and hands it to the
// Ui object. The window is see-through and click-through and never takes focus; it shows only while it is grabbed.
import QtQuick
import "floats.js" as Floats

Window {
    id: pic

    // The app's Ui object, the look, and the icons folder and file type.
    required property var ui
    required property var lk
    required property var res

    readonly property var sh: lk.shape.tray
    // The window's scale, which follows its screen's; a new one, as the tray's scale changes with it, draws the picture
    // again.
    readonly property real dpr: rescale.ratio
    // The picture's side in whole Qt units, so the grab has at least the tray's pixels; the Ui object scales it exactly.
    readonly property real side: Math.ceil(ui.trayPx() / dpr)

    // A grab is running, and another was asked for meanwhile.
    property bool busy: false
    property bool again: false

    // Draws the picture again and hands it over, as when the look changes; a draw asked during a grab follows it. A
    // system with no tray answers 0 pixels, so nothing is drawn.
    function draw() {
        if (ui.trayPx() <= 0)
            return;
        if (busy) {
            again = true;
            return;
        }
        busy = true;
        visible = true;
        Qt.callLater(grab);
    }
    function grab() {
        const started = badge.grabToImage(result => {
            ui.trayShow(result.image);
            done();
        });
        if (!started)
            done();
    }
    function done() {
        busy = false;
        if (again) {
            again = false;
            draw();
        } else {
            visible = false;
        }
    }

    onDprChanged: draw()

    flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus | Qt.WindowTransparentForInput | Floats.free
    color: "transparent"
    opacity: 0
    visible: false
    width: rescale.keep(side)
    height: rescale.keep(side)

    // Keeps the size above across display scale changes.
    Rescale {
        id: rescale
    }

    // Sized by the picture's side, not the window, so a grab before the window's first resize never finds it empty.
    Rectangle {
        id: badge
        width: pic.side
        height: pic.side
        radius: pic.side * pic.sh.radius_share
        color: pic.lk.palette.badge_bg
        Icon {
            anchors.centerIn: parent
            icon: pic.lk.icons.tray.glyph
            base: pic.res.icons
            ext: pic.res.ext
            px: pic.side * pic.sh.glyph_share
            tint: pic.lk.palette.badge_ink
        }
    }
}
