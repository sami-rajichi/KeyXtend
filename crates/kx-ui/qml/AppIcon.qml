// The app's own icon, or Settings' with its gear, in its own colours: the small drawing serves few pixels, as in the
// files made for the systems (`icons.toml` [app]). Readers skip it, as its control has the name.
import QtQuick

Image {
    id: art

    // The look, the drawings' folder and type (`res.art`, `res.ext`), the side in Qt units, and whether it is Settings'.
    required property var lk
    required property var res
    required property real px
    property bool gear: false

    readonly property var made: lk.icons.app
    // Its window's scale, so a screen of another scale picks again.
    readonly property real dpr: Window.window ? Window.window.devicePixelRatio : Screen.devicePixelRatio
    // Qt draws a file for a whole number of units, then rounds that times the scale to pixels; it shows in those very
    // pixels, so its edges stay sharp.
    readonly property int units: Math.round(px)
    readonly property int pixels: Math.round(units * dpr)
    readonly property bool small: pixels < made.small_below
    readonly property string drawing: gear ? (small ? made.gear_small : made.gear) : small ? made.small : made.full

    width: pixels / dpr
    height: pixels / dpr
    sourceSize: Qt.size(units, units)
    source: res.art + "/" + drawing + "." + res.ext
    Accessible.ignored: true
}
