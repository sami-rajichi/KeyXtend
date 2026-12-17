# 92. Our X11 windows follow one order, over one pixel of ours

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan; the owner's hands-on on Linux confirms it. Adds to ADR-0080 decision 3.

## Context

- Our windows are unmanaged on X11 and XWayland (ADR-0080), so the guard orders them itself with plain X11 restacks.
- Windows puts a window on top each time it shows, with the windows it owns above it. X11 leaves it where it was before it hid.
- GNOME draws unmanaged windows in the order they came on screen and passes over later restacks. Its `sync_actor_stacking` applies X11's order only when an app's window changed place, or when it finds an unmanaged window under an app's (Mutter 50.1, read and tried on 2026-12-17).
- So Snip's shadows lay over its windows, and the editor covered the keyboard that types in it.

## Decision

1. **One pixel of ours lies under everything.** Each connection that orders our windows keeps a shown, unmanaged window of one pixel off the screen's corner at the very bottom, so GNOME finds it and applies X11's order. It is put back down before each restack, as GNOME lifts it once as it shows.
2. **A window of ours that shows goes on top with those it owns,** as on Windows. The guard's watch hears it and restacks.
3. **A place the app gave a window stays.** One laid under another or under all, such as Snip's frozen screens, goes back there each time it shows. Both threads order under one lock, so frozen screens never cover the keyboard.
4. **On X11 a shadow shows first and its window just after,** as a GNOME desktop with no app window at all still draws by arrival.

## Consequences

- GNOME redraws the whole screen once for each change of its window order, as it does when an app's window is raised.
- KDE and plain X11 already follow X11's order; the pixel changes nothing there.

## Alternatives

- **Hide and show a window again to raise it:** it works on GNOME but the keyboard would blink.
- **A managed helper window:** it would show in the Activities view or the window list on some desktops.
