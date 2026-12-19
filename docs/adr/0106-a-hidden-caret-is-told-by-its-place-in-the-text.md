# 106. A caret whose place is hidden is told by its place in the text

- **Date:** 2026-12-19
- **Status:** Accepted (2026-12-19), from the owner's hands-on check on KDE, who missed it there. Replaces ADR-0099's consequence that a bare caret gives no Paste there.

## Context

- A click into a text box shows Paste by the caret (ADR-0041), and the strip hides it once the caret moves. It told one caret from another by its box on the screen.
- Most Wayland apps, and some on X11, hide that box, so a click there offered nothing. The owner missed Paste at once, as Windows shows it.
- These apps still tell the caret's place in the text, as a number of characters (`Text.CaretOffset`).

## Decision

1. **The look tells that number** (`SelSpot::offset`), only when the caret has no box it may trust. Windows and macOS never set it. It is a position, never text.
2. **Paste then sits by the keyboard,** where a selection's strip sits for the same apps: above it while there is room, else below. The rules stay: a click starts it, and a key, a press, a moved caret or `caret_s` ends it.
3. **A late caret is still the click's:** for `click_ms` after a click a moved caret takes Paste along, on every system. With Right-click hold on, an app gets a short click only once the hand let go, so its caret moves after our first look.

## Consequences

- An empty text box, whose caret has no box on X11 either, now offers Paste too.
- Linux hears clicks only through the mouse hook (ADR-0100), so this Paste needs its one-time password as well.

## Alternatives

- **Paste at every caret change, with no click:** it would show and hide as the user types; refused.
- **Keep it off and say so in the docs:** the user would miss on Linux what Windows gives; refused.
