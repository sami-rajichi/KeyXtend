# 83. Linux scrolls by a trip of the pointer

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan; the owner's hands-on on Linux confirms the feel.

## Context

- The pad scrolls the window the user pointed at before the keyboard (ADR-0029). Windows posts wheel messages to it from afar; X11 and Wayland have no such call.
- On X11 a wheel button sent to a window with `XSendEvent` is marked as sent, and toolkits that read X Input 2 never see it. AT-SPI moves only scroll bars, which browsers do not offer.
- ADR-0029 expected Wayland to scroll only what is under the pointer. The RemoteDesktop portal also gives a pointer device, whose motion is relative and needs no screen sharing.

## Decision

1. **A trip:** the pointer goes to the target, turns the wheel there and comes back, all in one write, so the server or the compositor handles it in one go and no trip is seen.
   - X11 uses `XTest`: an absolute motion there, the wheel's button, an absolute motion back.
   - Wayland uses the portal's EIS pointer: a relative motion there, whole wheel notches, the opposite motion back. The session of ADR-0075 asks for the keyboard and the pointer together, still one dialog.
2. **The target** is where the pointer came onto the keyboard, pushed `edge_px` past the edge it crossed. The window guard hears that entry from X11, and Xwayland tells it on Wayland. Coming back from our own trip is not an entry.
3. **Whole notches:** lines add up to notches of the wheel, as Mutter's EIS takes no less.
4. **No trip while a button is down,** as the press would be dragged along.
5. **The end is unknown:** nothing tells how far a window scrolls, so a scroll ends by Stop, a third tap, its time limit, the keyboard hiding or a closed target.

## Consequences

- It scrolls every app, native Wayland ones too, with no permission but the one typing already asks.
- The app sees the pointer arrive and leave, so something under that point may light up for a moment.
- On Wayland no box is known for a native window, so no outline shows there. GNOME keeps an unseen X11 window over the whole screen, which counts as no window.
- ADR-0075's "keyboard device only" no longer holds; the rest of it does.

## Alternatives

- **`XSendEvent`, AT-SPI scroll bars:** see Context; refused.
- **Page Up and Page Down keys:** they move the text cursor and go to the window with the focus; refused.
- **A second X11 pointer (X Input 2):** shows a second cursor, and toolkits handle two badly; refused.
