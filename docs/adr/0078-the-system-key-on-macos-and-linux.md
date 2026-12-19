# 78. The system key on macOS and Linux

- **Date:** 2026-12-12
- **Status:** Accepted (owner, 2026-12-12). Supersedes ADR-0065 decision 2's macOS and Linux lines, and settles its ⌘ clash.

## Context

- ADR-0065 gave the macOS system key the ⌘ drawing, which the Shortcuts key already shows (`icons.toml`), so two keys looked alike.
- On Linux the system key shows the word "Super". The owner finds the word too wide for the key and wants a mark (2026-12-12).
- Distribution logos are trademarks (ADR-0065 decision 4), and Ubuntu's would be wrong on Fedora or KDE.
- Linux laptops from TUXEDO print a penguin on this key and call it the Tux key [1]; Linux users ask other makers for the same [2].

## Decision

1. **macOS:** the system key shows the word "cmd" in English, French and Arabic, as French Apple keyboards print it; `[system_key] macos` is empty, so the word shows. The Shortcuts key keeps ⌘.
2. **Linux:** the system key shows our own penguin drawing, `assets/icons/penguin.svg`, filled in the key's text colour like `win-logo`. It is drawn by us, not copied from Larry Ewing's Tux image, so it needs no credit line.
3. **Names stay:** the screen reader still says "Command key" and "Super key" (ADR-0065's per-host keys); control and option keep their words.

## Consequences

- Both changes are token and text rows; no module changes.
- The label fit check covers each host's bottom row in English, French and Arabic.

## Alternatives

- **Ubuntu's logo:** a trademark, and wrong on other distributions; refused.
- **The word "Super":** too wide for the key (owner); refused.
- **The Windows logo, as most PC keys print it:** names another system; refused.
- **Sun's ◆ Meta mark:** few users know it; refused.

## Sources

1. TUXEDO, keyboards and the Tux key: https://www.tuxedocomputers.com/en/Infos/Help-Support/Frequently-asked-questions/Keyboards-Layouts_1
2. Framework community, a Linux or generic Super key: https://community.frame.work/t/replace-the-windows-key-with-a-linux-one-or-at-least-a-generic-super-one/7113
