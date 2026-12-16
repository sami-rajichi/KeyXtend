// The core's pixels to a Qt unit: the screen's scale, but points on macOS, which places windows in Qt's own units.
import QtTest
import "../qml/units.js" as Units

TestCase {
    name: "units"

    function test_only_macos_places_windows_in_qt_units() {
        for (const plugin of ["windows", "xcb", "offscreen"])
            compare(Units.scale(1.5, plugin), 1.5, plugin);
        compare(Units.scale(2, "cocoa"), 1);
        compare(Units.scale(1.25), Units.scale(1.25, Qt.platform.pluginName), "Qt's own platform by default");
    }
}
