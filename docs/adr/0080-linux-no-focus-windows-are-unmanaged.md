# 80. Linux no-focus windows are unmanaged

- **Date:** 2026-12-16
- **Status:** Accepted (2026-12-16), from P15's checks in the GNOME test PC. Replaces ADR-0074's decision 2 for our no-focus windows; the rest of ADR-0074 stands.

## Context

- ADR-0074 kept our windows managed, with the states a window manager keeps above others. On GNOME 46 with X11 that broke two things:
  - **New windows opened behind the app in front.** Mutter lowers a new window that a window above would cover, though it gives it the focus. It did so only while KeyXtend ran. Others met the same rule: [GNOME Bugzilla 534752](https://bugzilla.gnome.org/show_bug.cgi?id=534752), [gala bug 1350931](https://bugs.launchpad.net/gala/+bug/1350931), [Mutter issue 2185](https://gitlab.gnome.org/GNOME/mutter/-/issues/2185).
  - **A grey band lay above the keyboard.** The shadow window reaches past the screen's edge, and Mutter moved it back inside, 34 px too high.
- X11 has a window kind for what we are: an override-redirect window, which menus and tooltips use. The window manager leaves its place, order and focus alone.
- A test window of that kind in the same place cured both faults, took its clicks and never took the focus.

## Decision

1. **Every no-focus window of ours is unmanaged on X11 and XWayland.** Its QML flags take `Floats.free` from `floats.js`, which is Qt's `BypassWindowManagerHint` on the `xcb` platform and nothing elsewhere.
2. **Settings stays managed**, as it takes the focus, moves and minimises like any app window. The Snip windows stay managed too, until Snip ships on Linux.
3. **The guard raises unmanaged windows itself**, with a plain X11 restack, and adds them to the order it reads, as no window manager lists them.

## Consequences

- New windows of other apps open in front, under the keyboard only, and our shadow stays where it is drawn.
- No window manager keeps these windows above others: the guard's watch thread does, as on Windows (ADR-0013).
- The window manager can no longer move, minimise or tile the keyboard, which it never should.
- GNOME draws its own menus and the Activities view over every app, unmanaged windows included.

## Alternatives

- **Managed, with keep-above only while the keyboard is clicked:** it would flicker and lose the top place to every new window; refused.
- **A strut that reserves the keyboard's place:** it resizes the user's windows each time the keyboard shows or moves; refused.
- **No shadow on Linux:** it cures the band but not the lowered windows, and plain windows are not what the owner wants; refused.
