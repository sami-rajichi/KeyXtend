# 105. A system's table hides the settings rows that do nothing there

- **Date:** 2026-12-18
- **Status:** Accepted (2026-12-18), from P15's Linux checks. Adds a key to ADR-0076's table and to ADR-0063's desk.

## Context

- Some settings change nothing on a system whose adapter cannot do the thing: Linux lists no programs to pick from, tells no page's end and records no video.
- Such a row misleads: the user changes it and nothing happens. The owner's rule is that what cannot be tried by hand stays hidden.

## Decision

1. **The adapter's table names them.** `ships.toml` takes `hides`, each row as `module.key`. A module the table does not offer, a missing key or a row named twice fails, and a test proves each name is a real row.
2. **The kernel's desk leaves them out.** The app hands them over before the load (`Kernel::hide_row`), and the desk drops them from the owner's page. The settings file keeps their values.
3. **The history shortcut asks the system.** Its row hides wherever the shortcuts port names no such shortcut, as that depends on the desktop: KDE has one, GNOME and macOS have none.

## Consequences

- Linux hides "Apps that need real key presses", "Stop at the end" and Snip's two video rows; macOS hides the first two. Windows hides none.
- When an adapter learns to do the thing, its name leaves the table in the same change.

## Alternatives

- **Dim the row with a reason:** a line the user can never act on; refused.
- **Ask every port whether each setting works:** many new port methods for a fixed fact of an adapter; refused.
