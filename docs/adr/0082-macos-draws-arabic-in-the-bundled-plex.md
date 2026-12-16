# 82. macOS draws Arabic in the bundled Plex, and key words smaller

- **Date:** 2026-12-16
- **Status:** Accepted (2026-12-16), from P15's macOS fit; a friend's Mac check after P14 confirms the look. Replaces ADR-0079's point 3 for Arabic.

## Context

- On GitHub's Macs Qt finds no "SF Arabic" family, so Native drew Arabic in Geeza Pro, whose tall lines overflowed the Settings, clip and voice pages.
- Apple's UI font sets the modifiers' words 10 to 17 % wider than Segoe UI, so they shrank unevenly on small boards.

## Decision

1. **Arabic on macOS takes the bundled IBM Plex Sans Arabic**, then Noto Sans Arabic, as on Linux.
2. **A system's row in a theme may set its own `mod_legend_px`**, the size of the words on modifier keys; Native on macOS takes 9 in place of 11.
3. **macOS prints "esc" and "AltGr"** in every language, as short as Apple's own key words.

## Consequences

- Arabic looks the same on Linux and macOS, and needs no font a Mac may lack.
- Windows and Linux keep their fonts, words and sizes.
- "option", and "control" in Native, still shrink on the smallest board; `docs/items/P15.md` keeps that open.

## Alternatives

- **Geeza Pro with taller pages:** a layout change across three windows for one font; refused, as ADR-0079 did for Noto.
- **Apple's private Arabic UI font names:** they are not public names and may change; refused.
