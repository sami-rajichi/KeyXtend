# 86. The focused box on Linux comes from the accessibility bus

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan.

## Context

- Word suggestions need the few words before the caret of any app's box, and must never read a password (ADR-0033). Windows gives both through UI Automation.
- Linux has one interface for this, AT-SPI 2, on a bus of its own that X11 and Wayland share. GTK, Qt, Firefox and Chromium speak it.
- Firefox and Qt tell nothing until the session says an assistive program runs.

## Decision

1. **One watch over AT-SPI** (`field::LinuxFieldWatch`, `a11y.toml`), under the shared run `kx_platform::field` that Windows uses, for X11 and Wayland alike.
2. **It turns the session's accessibility switch on** (`org.a11y.Status`, `IsEnabled`) as it starts, and never turns it off.
3. **What is read:** a box's role and states at each focus change, and on ask at most the few words before its caret.
4. **What is never read:** a password box, a terminal and a box of unknown kind. A box of one line that shows marks in place of its letters is a password box, as GTK gives many of them no such role.
5. **The word packs** are mapped read-only by one Unix adapter (`kx-platform-unix`'s `UnixWordPacks`), and lie in `bin/words` beside the program.

## Consequences

- GNOME keeps the switch in the user's settings, so it stays on after KeyXtend quits; another assistive program may need it by then. Apps then do a little more work.
- An app started before the switch was on may tell nothing until it is started again.
- GTK 4 tells no place on the screen for its text on Wayland, so nothing that must sit beside the text can use this there.
- An app that tells nothing gives suggestions from what our own keys typed, as on Windows.

## Alternatives

- **An input method (IBus, Fcitx):** it would see the text of every app, but must replace the user's own, and only one can run; refused.
- **Our own keys alone:** right until the caret moves by a click; it stays the fallback.
