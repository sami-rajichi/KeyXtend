// The flag every window that floats over the user's app adds on X11, natively or through XWayland (ADR-0080).
.pragma library

// Qt's name for its X11 platform.
const X11 = "xcb";

// Unmanaged on X11, as GNOME opens each new app behind the one in front while a managed window stays on top, and pushes
// a managed window back inside the screen; no other platform needs a flag.
const free = Qt.platform.pluginName === X11 ? Qt.BypassWindowManagerHint : 0;
