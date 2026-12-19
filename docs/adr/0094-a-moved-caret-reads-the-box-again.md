# 94. A caret that moved without our keys reads the box again

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), from P15's live checks in the GNOME test PC.

## Context

- Word suggestions follow our own keys, and read the box again after a click outside our windows (ADR-0033). On Windows the mouse module's hook tells that click.
- Wayland tells no program of a click elsewhere, and macOS would ask for one more permission. After a click inside the same box, the lane kept the words of the old place.
- Apps tell screen readers when their caret moves: `object:text-caret-moved` on the accessibility bus, `AXSelectedTextChanged` on macOS. Neither holds text.

## Decision

1. **The box's run also tells the caret's moves** to a module that asks (`FieldRun::hear_caret`). Linux and macOS tell them; Windows tells none, as its clicks are told already.
2. **Our own keys move the caret too.** A move within `[predict] caret_ms` after a key of ours, or just before the keyboard tells that key, is its echo and changes nothing.
3. **Any other move counts as a click** once the caret has rested `caret_ms`: the word ends unlearned and the box is read again. An arrow or a shortcut of ours counts as such a move, as only the app knows where it led.
4. **A box that turns into another kind while it holds the focus is told again**, under the same id, and read afresh. GNOME's Text Editor calls its box read-only while a file loads, and says it may be written with no word of the focus.
5. **Nothing is read at the move itself**, and a password box, a terminal or a panel's line stays unread as before.

## Consequences

- The lane follows clicks, arrows, a second keyboard and an app's own jumps, a fifth of a second later, and a file just opened.
- An app slower than `caret_ms` makes one read too many; the word then goes on from what the box holds, and is still offered.
- An app that tells no caret keeps the lane of our own keys, as before.

## Alternatives

- **Reading the box after every key:** one more wait on the app for each letter; refused.
- **A global mouse watch:** does not exist on Wayland, and needs the Input Monitoring permission on macOS; refused.
