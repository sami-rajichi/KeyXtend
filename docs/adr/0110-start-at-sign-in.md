# 110. The keyboard starts when the person signs in, and a switch in Settings turns that off

- **Date:** 2026-12-20
- **Status:** Accepted (2026-12-20), by the owner with the release design. Adds a port beside ADR-0076's, a row to ADR-0063's page, and one reason to hide a row to ADR-0105's.

## Context

- Someone who types only with KeyXtend cannot start it without a keyboard. Windows' own On-Screen Keyboard can start at sign-in; ours must too, without anyone having to find out how.
- Each system keeps its own list of programs started at sign-in, with its own page to turn one off there. An app that writes itself back after that takes the choice from the person.

## Decision

1. **The installer writes the entry, for everyone:** Windows' full version under the PC's `Run` key, Linux's package in `/etc/xdg/autostart`. Only its command gives the flag `--sign-in`. The app writes no entry by itself at a start.
2. **The switch is the first row of Features and system**, `[kernel] sign_in`, on by default. A start with `--sign-in` reads it before anything else and ends at once, quietly and with success, when it is off. So one click turns the start off without rights over the installer's entry. A settings file that does not read keeps the start: damage never takes the keyboard away.
3. **The row shows what the next sign-in will do,** read from the system as the window or the section opens: on when an entry starts this copy, the system has not turned it off, and the setting is true.
   - An entry without the flag starts this copy whatever the setting says: macOS's login item, or one a person made by hand or in their desktop's page. The row then shows on until that entry goes.
   - Where the system will not tell, the row shows the setting's own value, with a note.
   - A click to on sets the setting, and adds the person's own entry when none starts this copy, as with the portable version. A refused entry changes nothing and is told on the row.
   - A click to off always clears the setting, and asks the person's own entry to go when it starts this copy. So it ends every start with the flag; one without it that will not go keeps the row on, with the refusal told there.
4. **An off in the system's own page wins.** The row shows off with a note saying where to turn it on again; KeyXtend reads that mark and never writes it, and never removes the entry it turned off. A click asks the system again first.
5. **A sign-in start shows the keyboard,** also as a second copy, where it acts as `--show`.
6. **A port, `SignIn`,** hides the three systems, and says whether a start obeys the setting. Its names and forms are in each adapter's table. `cargo xtask dev-install` takes in Windows' `signin/entry.rs` by its path, as the build tool depends on no adapter (tidy rule D2).
   - **Windows:** one value under `Run` in either hive that starts this program, in any letter case. An odd first byte of its mark in `StartupApproved` means off; only the mark in the entry's own hive counts.
   - **Linux:** `keyxtend.desktop` in the person's autostart folder, then in the system's ones; the first one found counts. `Hidden`, `X-GNOME-Autostart-enabled`, `OnlyShowIn` and `NotShowIn` mean off.
   - **macOS:** the app's own login item (`SMAppService`, macOS 13 and later), from an app bundle only. "Requires approval" means off. macOS gives it no flag, so no setting ends it, and the item is there only while the start is on.
7. **On macOS the first start ever adds the item,** as no installer runs there. The settings file is saved first, and one set aside as damaged counts too, so an item removed later never comes back by itself.
8. **The row hides where it can do nothing:** a system whose port offers nothing, and a hidden run (ADR-0037), whose entry would be lost with the package.

## Consequences

- The installer must write exactly the table's value and command, and the release checks compare them. Under another name the row shows off, and without the flag the switch cannot end the start.
- On Windows the marks are not documented by Microsoft. Their format, and that each counts for its own hive, come from one Windows 11 PC, and nobody has tried it with two real entries. Should a mark in the other hive count too, the row says on while nothing starts, which locks nobody in.
- An unknown mark counts by its first byte alone. One over the table's limit is refused, so the row then follows the setting.
- `--sign-in` is no command a person types, so the app's help text does not name it.
- A copy started by the portal of a sandboxed package (Flatpak) would need another port; none ships.

## Alternatives

- **Remove the installer's entry at the switch:** it needs an administrator, and a repair brings it back; refused.
- **A scheduled task or a service:** stronger than needed, and not in the page where people look for start-up programs; refused.
- **A delay after sign-in:** Windows already delays these entries a little, and the person waits to type; refused.
