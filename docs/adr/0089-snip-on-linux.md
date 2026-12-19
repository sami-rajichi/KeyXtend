# 89. Snip on Linux: the X server's pixels, or the Screenshot portal's

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan; the owner's hands-on on Linux confirms it. Fills ADR-0056's ports on Linux and ends the Snip part of ADR-0080 decision 2.

## Context

- Snip freezes every screen as raw pixels, offers the windows in view, and asks the system where to save (ADR-0056).
- On X11 any app can read the screen. On Wayland none can: an app asks the Screenshot portal, which asks the user once and then leaves a PNG file.
- Neither keeps a window out of a capture, and our process decodes no image file (ADR-0004).

## Decision

1. **X11:** the freeze reads the root window's pixels (`GetImage`), every screen in one go, and the window manager's list gives the windows, front first.
2. **Wayland:** the freeze asks the Screenshot portal, with no dialog of its own. The file is read and deleted at once, the media worker turns it into a bitmap, and each screen is cut from it. The app never decodes it.
3. **Our windows hide for the moment.** A refused shield already makes the keyboard step aside (ADR-0056); the freeze then waits `settle_ms`, so the window manager has drawn the screen without them. Once the screens are frozen the picture is taken, so the keyboard comes back as its bubble; a countdown or a recording would hide it again.
4. **The dialogs are the FileChooser portal's,** which shows them in its own process, so no job of our worker does. The checks of their answers are one code for every system (`CheckedFileAsk`).
5. **Snip's windows are unmanaged on X11 and XWayland too,** as our others are. As such a window lies over every dialog, they hide while the system's dialog shows, and the keys go to the dialog, so a name can be typed there.
6. **No video yet.** Both video keys dim, as on a Windows without its codecs.

## Consequences

- No new dependency: `ashpd` gets its `screenshot` and `file_chooser` parts.
- On Wayland the Window way finds no window, as Wayland tells no app of another's. On a scaled Wayland screen the picture has X11's pixels, fewer than the screen's own.
- A picture of all screens past 64 MB, such as two of 3840 by 2160, is refused on Wayland with Snip's own note.

## Alternatives

- **The ScreenCast portal with PipeWire:** it also allows video, but brings PipeWire's library and shows a sharing sign; it is the way to add video later.
- **GNOME Shell's own screenshot call:** closed to other apps since GNOME 41.
- **`XShmGetImage`:** faster on X11 but needs shared memory and `unsafe`; the plain read of one screen is fast enough.
