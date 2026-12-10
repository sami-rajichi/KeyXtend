import QtQuick

// A window base type, as Glow is: its own non-visual children hold JS methods (tst_gc_hole).
Window {
    id: base
    visible: false
    property bool heard: false
    // Reaches the child without a property that holds it, as a held child is always kept.
    readonly property var probe: () => keeper

    Connections {
        target: base
        function onTitleChanged() { base.heard = true; }
    }
    QtObject {
        id: keeper
        function keep() { return true; }
    }
}
