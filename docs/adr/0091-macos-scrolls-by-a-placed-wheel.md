# 91. macOS scrolls by a wheel event placed at the target

- **Date:** 2026-12-18
- **Status:** Accepted (2026-12-18), from P15's scroll pad on GitHub's Mac; a friend's Mac check after P14 confirms the feel.

## Context

- The pad scrolls the window the user pointed at before the keyboard (ADR-0029). Windows posts wheel messages to it from afar; macOS has no such call, as on Linux (ADR-0083).
- A wheel event goes where the pointer is when macOS handles it, so a timed trip there and back scrolled 0 to 90 of 150 on GitHub's Mac. A wheel event that carries its own place scrolled 150 of 150, and so did one followed at once by the move back.
- macOS tells no app where the pointer entered another app's window. A global watch of pointer moves needs no new permission, but it also hears the moves over our own panels, as macOS sends them to the app in front.

## Decision

1. **A placed wheel:** one wheel event carrying the target's place, then the pointer's move back to where it was, posted in one go under the permission typing already needs. The run itself is `kx-platform-unix`'s, shared with Linux.
2. **The target** is the last place the pointer was over another app, heard by a global watch of moves and left clicks while the scroll module runs. A move whose own place would take a click to a window of ours (`windowNumberAtPoint`) is skipped, so the place is never the keyboard itself; the pointer may have gone on before macOS tells the move.
3. **Small steps:** the wheel turns in points, a quarter of a line each, at most `most` turns at once (`scroll.toml`), so a slow scroll moves smoothly.
4. **No trip while a button is down,** and the end is unknown, as on Linux (ADR-0083).

## Consequences

- It scrolls every app with no permission beyond the one typing has, and the pointer is back before the next frame.
- An app that reads the pointer itself may see it at the target for an instant.
- Only GitHub's Mac has tried it; a friend's Mac checks the feel and trackpad-style apps after P14.

## Alternatives

- **An unplaced wheel event after a move:** lands wherever the pointer is when macOS gets to it; refused.
- **Posting the event to the target app's process:** scrolled nothing on GitHub's Mac; refused.
- **Accessibility scroll actions:** only scroll bars offer them, and browsers do not; refused, as on Linux.
- **An event tap to see where the pointer enters:** hears the same moves through a lower-level door that macOS guards more strictly; refused.
