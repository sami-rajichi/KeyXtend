# 79. Each system's fonts in a theme

- **Date:** 2026-12-13
- **Status:** Accepted (2026-12-13), from P15's Linux fit; the owner confirms the Arabic look at the Linux hands-on. Updates the design spec's Native font line for Linux and macOS.

## Context

- Native named Windows' fonts only (Segoe UI), so on Linux and macOS it drew in whatever fallback Qt found.
- The free desktops' UI fonts differ: Ubuntu Sans (Ubuntu 24.04 and later), Adwaita Sans (GNOME 48 and later), Noto Sans (KDE), Cantarell (older GNOME); macOS has its system UI font.
- Noto Sans Arabic's lines are 2.11 times its size, against Segoe UI's 1.33 and IBM Plex Sans Arabic's 1.5, so the clip, voice and Settings pages overflowed on Linux.

## Decision

1. **Per-system tables:** a theme may add `[theme.hosts.<system>]` with its own Latin, Arabic and mark fonts and font metrics; the top-level fonts stay Windows'. The hub builds its themes for the running system only (`Themes::on`).
2. **Native on Linux:** Ubuntu Sans, Adwaita Sans, Noto Sans, Cantarell, with Ubuntu Sans's metrics; Arabic takes the bundled IBM Plex Sans Arabic, then Noto Sans Arabic.
3. **Native on macOS:** the system UI font with SF Pro's metrics; Arabic takes SF Arabic, then Geeza Pro, then Noto Sans Arabic; marks take the bundled Noto Sans Arabic, which the asset tests check.
4. **Windows unchanged:** its fonts, metrics and look are as before.

## Consequences

- On a desktop without Ubuntu Sans, legends sit by Ubuntu Sans's metrics in another font, a little off; other distributions are outside P15.
- Native on Linux draws Arabic in Plex, which has no LRM or RLM; ADR-0022 uses no direction marks, so nothing changes today.
- macOS's metrics and font name are checked only on GitHub's Macs until a real Mac's check.

## Alternatives

- **Keep Noto Sans Arabic and redesign the pages for its tall lines:** a layout change across three windows for one font; refused.
- **Bundle Noto Sans Arabic UI:** a new font to ship and check, for the same result as Plex; refused.
