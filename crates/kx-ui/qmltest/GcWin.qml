import QtQuick

// A window over GcBase, as SnipStrip is over Glow: its own children allocate while Qt still makes it (tst_gc_hole).
GcBase {
    component Busy: QtObject {
        function f0() {}
        function f1() {}
        function f2() {}
        function f3() {}
        function f4() {}
        function f5() {}
        function f6() {}
        function f7() {}
        function f8() {}
        function f9() {}
    }

    Busy {} Busy {} Busy {} Busy {} Busy {}
    Busy {} Busy {} Busy {} Busy {} Busy {}
    Busy {} Busy {} Busy {} Busy {} Busy {}
    Busy {} Busy {} Busy {} Busy {} Busy {}
}
