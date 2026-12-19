# 74. Linux windows go through X11

- **Date:** 2026-12-13
- **Status:** Accepted (owner, 2026-12-12, with P15's plan and its "through XWayland" answer).

## Context

- The keyboard must stay on top and never take focus from the app the user types into (ADR-0013).
- On GNOME's Wayland no app may keep its own window on top or refuse focus. GNOME 50 dropped its X11 session, and KDE Plasma 6.8 drops X11 too, while XWayland stays on both.
- KDE's layer-shell route (LayerShellQt) exists only on KWin.
- X11 window managers follow EWMH:
  - Mutter and KWin focus a window only when its input hint is true or it lists `WM_TAKE_FOCUS` (Mutter `window-x11.c`; KWin `acceptsFocus`), and Qt always adds `WM_TAKE_FOCUS` (`qxcbwindow.cpp`).
  - Both keep a keep-above window in their top layer (Mutter `stack.c`, KWin `layers.cpp`).
  - KWin reads a window's type only once (`x11window.cpp`), while Mutter reloads it.
- Onboard and Florence, two Linux on-screen keyboards, keep a normal or utility window with keep-above, no focus and skip-taskbar.

## Decision

1. **Qt uses `xcb` on Linux**: natively on X11, and through XWayland on Wayland. A `QT_QPA_PLATFORM` the caller already set is kept.
2. **The X11 guard** (`kx-platform-linux` `x11/`):
   - keeps the utility type Qt gives a `Qt.Tool` window;
   - asks the window manager for ABOVE, SKIP_TASKBAR, SKIP_PAGER and STICKY through root client messages;
   - sets the input hint false and removes `WM_TAKE_FOCUS`;
   - raises our windows with `_NET_RESTACK_WINDOW` as a pager, owners before their pop-ups and tips.
3. **A watch thread** lifts our windows back when another window covers them, bounded by `LiftCap`.
4. **Screens** come from RandR monitors cut to the work area, with Mutter's per-monitor work areas where it publishes them, and one `Xft.dpi` scale, as X11 reports one.
5. **A Wayland session without XWayland** ends the app with a plain error.

## Consequences

- One window route serves X11 and Wayland, GNOME and KDE; typing still takes the session's own route (ADR-0075).
- On Wayland, X11 cannot see which native window has the focus, so the guard gives no focus back there.
- Mixed scales per monitor show at one scale through XWayland.
- Only a real GNOME and KDE session can confirm focus, stacking and work areas, which G16 checks.

## Alternatives

- **Native Wayland windows:** GNOME offers no keep-above and no focus refusal to apps; refused.
- **LayerShellQt on KDE:** KWin only, and LGPL; kept as KDE's fallback should G16 fail there, by a new ADR.
- **The dock window type:** KWin reads the type once, and docks change struts and focus rules; refused.
