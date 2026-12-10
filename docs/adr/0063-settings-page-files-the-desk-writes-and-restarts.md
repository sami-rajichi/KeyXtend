# 63. Settings: page files, the desk, writes and restarts

- **Date:** 2026-11-28
- **Status:** Accepted (2026-11-28), from the P13 design the owner approved; the write path and the live flag are the builder's calls, after the P13 probe. Amended as built (2026-12-05). Supersedes ADR-0015's *Changes* line ("changing a module's settings restarts that module … until P3 adds a live settings handle") and adds to its *Repair* the malformed `version`, the read-only newer section and the file's header line; its other lines stand.

## Context

- Every behaviour is a setting with a default and safe limits, but a user with clicks only can change one only by editing a file. P13 builds the Settings window ([design](../superpowers/specs/2026-11-28-settings-design.md)).
- Each module checks its own section in its `settings.rs`. The Voice panel's `options.toml` and `OptionRow` (P11) already list rows by key and try each step against that check.
- Today there are three write paths:
  - a module saves the values it sets itself through its `SettingsHandle`, with no restart;
  - `Kernel::set_setting` saves one value from outside, announces `SettingsChanged`, and restarts the owner and its dependents;
  - `Kernel::set_enabled` switches a module and its dependents on or off and saves `[kernel] disabled`, which `set_setting` refuses with `SwitchKey`.
- The P13 probe ([note](../research/2026-11-28-settings-write-probe.md)) timed a `[keyboard]` restart against a `[ui]` live apply over the fakes, as medians of 7 writes in six runs:
  - restart 2.15 to 2.85 ms, live 1.91 to 2.58 ms: within noise of each other, and the file save is most of it;
  - no module listens to `SettingsChanged`, so an outside write reaches a running module only by a restart;
  - a `[keyboard]` restart also restarts `ui`, and a `[layouts]` one restarts the keyboard and `ui`.

## Decision

Decided with the owner on 2026-11-28; the design is [`2026-11-28-settings-design.md`](../superpowers/specs/2026-11-28-settings-design.md) (How it works, approach A). Decisions 9 and 10 follow the probe.

1. **Page files.** Each settings owner (the `ui` module, the kernel and every `kx-mod-*` with settings but the layouts, whose `page` is empty) ships `settings-page.toml` beside `defaults.toml`, and `SettingsSpec` gains `page`. It lists rows by key, each with its section, order, main or Advanced, and ties:
   - kinds: switch, number, choice, chips to tick, toggles (several flags on one row), list, button and sub-page;
   - a number moves by a step, by listed steps or by another key's value (`step_key`, as `size` by `size_step`), reads in a unit (counts, seconds, minutes, ms, MB, percent, days, hours, pixels), and `never` reads 0 as Never;
   - a choice is listed, or filled from a source (`choices_from`: themes, sites or languages), and drawn in a style (chevrons, segments, keys, cards, or a switch with its shortcut, `chord`);
   - `under` names the switch that makes a row live, and `tie` the row a refusal names.
2. **Ranges stay in each `settings.rs`.** A step is tried against the section's own check before it is offered, a refused step dims its button, and the muted range shows the limits found by trying steps. A row the page file ties to another names that row in a translated hint, so no module returns new message types.
3. **The desk reads and checks.** The kernel offers a `SettingsDesk` port, gated by a new `EditSettings` capability granted to `ui` only. It lists the sections with their page, effective values and defaults; `try_values` checks a set of changes laid over them, as the file would; `features` lists each feature's state (on, off, kept off, failed, blocked, or waiting for a provider). It writes nothing, and any other caller gets nothing.
4. **Other writes go through the app's drain.** The Settings hub sends `Request::SetValues` for one section, or `Request::SetEnabled` for a feature, on the UI's request queue. The app's kernel thread drains them into the kernel's `set_values` and `set_enabled`.
5. **One validated save.** `set_values` checks the section as the file would, saves once and announces `SettingsChanged`. Unless the section is live, it then restarts the owner and its dependents, as `set_setting` does, once per write. A refused value is never saved.
6. **Features.** The Features page uses `Request::SetEnabled`, so `[kernel] disabled` keeps its own path, and no refusal shows bare:
   - a failed feature, or one a hidden run keeps off (`KeptOff`), shows why and a Try again;
   - one that waits for a failed provider offers Try again on that provider, and one that waits for a provider the user switched off names it instead;
   - a blocked one, which can never start, shows its reason alone;
   - a module whose manifest sets `essential` (the `ui`, the keyboard, the layouts) is never switched off: the kernel refuses with `Essential`, ignores it in `[kernel] disabled` and leaves it off the Features page.
7. **`[ui]` stays live.** `[ui]` keys go through the ui module's own settings handle and apply without a request or a restart, after the same pause as every section (decision 8).
8. **One write per burst.** Clicks on one section within `[ui] apply_ms` become one write. Closing Settings, or Quit, mid-burst still writes.
9. **Restart by default, live by choice.** A write restarts its owner unless the section sets the new `SettingsSpec.live` flag. A live section re-reads its own section on `SettingsChanged`, and the kernel skips its restart.
10. **Live only where needed.** As built, no section is live: the keyboard's shortcut pages and side block show at once through the usual restart. More sections go live later if the owner's check shows a need.
11. **Settings keeps its page.** The ui hub outlives a `ui` restart (`Hub::attach`, `Hub::detach`), so a `[keyboard]` write leaves the Settings window on its page. The owner's manual check watches a `[keyboard]` change for flicker.
12. **File edges.**
    - A section whose `version` is newer than ours shows read-only, with a note.
    - A save that fails holds the value for this run and shows the "not saved" notice once.
    - A malformed `version` reads as the current one, so each value is repaired on its own.
    - The settings file starts with a short header line: "A value out of its range is put back to its default."
13. **Bounded values only.** Text and list values show as bounded choices: the clipboard's separator line (none, dashes or stars), the voice history's joiner (a space or none, as a typed line break would press Enter in the app) and Quick-fill's check days as chips. A file value no choice matches shows "Custom" and is kept.
14. **No secret in Settings.** The Backup page, Voice and Snip buttons open their own panels, with their own key rules (ADR-0040), so no secret is typed into Settings. The logs name the keys a write changes, never their values.
15. **Sourced lists.** An owner offers its named lists by source (`SettingsSpec.offers`), so the hub lists the selection helper's sites and languages without depending on it. A notice's question may take its answers from such a list (`NoticeAsk.picks`): the first Translate with no target set asks with the user's languages, and a pick saves the target and the yes.

## Consequences

- Adding a row is one table line and its texts; no section gets its own QML page.
- Until a module applies its own section, a write restarts it and its dependents. A `[keyboard]` write restarts `ui` too, and a minimised keyboard's bubble must come back after it.
- A `[snip]` write restarts Snip, which cancels a running recording, as an outside change does today (`docs/items/P13.md`).
- Likewise a `[vault]` write closes Quick-fill's panel, which drops a New or Edit not yet saved, and a `[voice]` write stops a dictation; the hands-on check watches both.
- `[kernel]`'s log detail and log size restart nothing; they apply at the next start.
- `EditSettings` joins the grants and the kernel's security note; a forged `Request` stays in-process only.
- The ui holds `OpenFolder` for Open my settings folder, a third holder after voice and Snip (ADR-0046, ADR-0056). Its manifest requires the folder reveal, so each host's app must register one or the essential ui does not start; the gate also reaches the player (`MediaOpen`), which the ui never asks.
- Two ports grew for the Keyboard section: `KeyboardFace::shortcuts` lists the shortcuts Arrange tiles, and `ChipRoom` tells prediction how many chips the hidden top-bar parts free.
- The `Ui` object's cxx-qt block moved whole to `bridges/ui_bridge.rs`, which `bridges/ui.rs` names with `#[path]`, as cxx-qt takes a QML module's bridges from one folder; tidy F3 still sees it inside `src/bridges/`.

## Alternatives

- **Hand-built QML pages per section (design B):** faster to start, but every range and step would repeat in QML; refused under the no-hardcode rule.
- **Ranges exported as data from each module (design C):** the cleanest long term, but it reworks all twelve modules' settings now; kept as a later option.
- **Live by default:** every module would need its own apply first, and none listens to `SettingsChanged`; the probe shows a restart costs about what the save costs. Refused.
- **Writes through the desk port:** the kernel lives on the app's kernel thread, which already drains Try again and Quit, and a write that restarts `ui` cannot run inside a call from `ui`. Refused.
- **Save, then restart once:** the owner allowed it if changes applied at once prove slow or make the keyboard blink; it stays the fallback, as the hub flushes writes in one place, so a Save (n) button can replace the pause. The real-module timing kept changes applied at once (keyboard 10.05 to 10.61 ms, clipboard 2.71 to 2.98 ms), and the hands-on check decides.
