// What our windows ask of X11's window managers, natively or through XWayland (ADR-0080).
.pragma library

// Qt's name for its X11 platform.
const X11 = "xcb";

// Whether a window manager may give a window another size than it asked for: it maximises one that does not say its size
// is fixed, GNOME a big one as it opens (P15). No other platform does.
const managed = Qt.platform.pluginName === X11;

// The flag every window that floats over the user's app adds: unmanaged on X11, as GNOME opens each new app behind the
// one in front while a managed window stays on top, and pushes a managed window back inside the screen; no other
// platform needs a flag.
const free = managed ? Qt.BypassWindowManagerHint : 0;
