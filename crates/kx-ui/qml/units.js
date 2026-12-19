// How many of the core's pixels one Qt unit is, where a window or a box is placed.
.pragma library

// Qt's name for its macOS platform.
const COCOA = "cocoa";

// The scale of something drawn at `dpr` image pixels to a Qt unit: macOS places windows in points, Qt's own units,
// whatever a screen's scale (kx-platform-macos's `screens`); elsewhere the core's pixels are the screen's.
function scale(dpr, plugin) {
    return (plugin || Qt.platform.pluginName) === COCOA ? 1 : dpr;
}
