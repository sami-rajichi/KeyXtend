.pragma library
// The real pointer and the tests: a hand on the mouse during a run must not move a test's hover.

// How far from the screen's corner a keyboard under test sits: past Qt's offscreen pointer at (10, 10) device pixels,
// which enters each window shown over it and would hover the grip, and close enough that every key stays on the screen.
const offCorner = 12;
// How long a test waits for a window to settle, in ms, as the tests' other waits.
const settleMs = 2000;

// Makes each window in `windows` click-through for the real pointer, setting its flags once as a value; the test's own
// mouse events still reach it.
function through(windows) {
    for (const w of windows)
        w.flags |= Qt.WindowTransparentForInput;
}

// Test case `t` waits until window `w` sized its content: a window shown for the first time does so only when Qt hears
// its first resize, on a later event pass, and the test's pointer lands on nothing before then.
function sized(t, w) {
    t.tryVerify(() => w.contentItem.width === w.width && w.contentItem.height === w.height, settleMs, w.title + " sized");
}

// Test case `t` waits until keyboard window `face` showed and ran its first guard, which closes any waiting tip, then
// puts it clear of Qt's offscreen pointer and waits for its layout.
function clear(t, face) {
    t.tryVerify(() => face.guarded, settleMs, "the keyboard shows");
    face.at = Qt.point(offCorner, offCorner);
    t.verify(t.waitForPolish(face), "laid out");
}
