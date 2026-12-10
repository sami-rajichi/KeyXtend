# Phase 13: Settings window, themes and languages (v0.9)

## Goal
- One themed Settings window, in the keyboard's language, reaches every setting the owner chose; then P13's hardening: the two memory must-fixes and the Arabic text fixes.
- Design: `docs/superpowers/specs/2026-11-28-settings-design.md` (owner, 2026-11-28; mock-up `design/settings.html`, layout A); `docs/items/P13.md`. One part, one pull request.

## Scope
- In: the Settings window and its 13 sections, sub-pages and Advanced pages; the theme in Settings and the palette button gone; the minimal keyboard; per-platform key labels and neutral texts; the P1 panel parts moved; focus tracking; the memory must-fixes; the Arabic text fixes; the leftover notes the triage keeps in P13.
- Out (owner, 2026-11-28): the quick strip; backdrop and accent choices; the voice dashboard, Quick-fill PIN, low-memory mode, quiet restart, whole-keyboard backup (later); new or hidden shortcuts; macOS and Linux adapters (P15). Other notes move as `docs/items/P13.md` lists.

## Design notes
- **Touched:** `kx-module-api`, `kx-kernel`, `kx-settings`, `kx-platform`, `kx-platform-windows`, `kx-platform-fake`, `kx-ui`, `kx-theme`, `kx-mod-keyboard`, `kx-mod-layouts`, `kx-mod-selection`, `kx-mod-predict`, every module's crate root (a page file), `apps/keyxtend`, `tools/kx-gates`, `xtask`, `spike/`.
- **Page files:** each settings owner ships `settings-page.toml` beside `defaults.toml`: rows by key, kind (switch, number, choice, list, button, sub-page), step or choices, unit, Advanced or main, order, and ties. `SettingsSpec` gains `page`. Ranges stay only in `settings.rs`; the Voice panel's `options.toml` model is generalised, not copied.
- **Ports (`kx-module-api`):**
  - `SettingsDesk` (capability `EditSettings`, granted to `ui` only): the sections with their page and effective values, `try_value` against the section's own check, `set_values` for one section, `set_enabled` for a feature.
  - `Host`: which system runs us (Windows, macOS, Linux), set once by the app; picks the key-label and text variants.
  - `ports/shortcut` gains `arrange`: ticked ids first in tick order, the rest in order, flowed by each page's room.
- **Ports (`kx-platform`):** `OpenApps`: the visible apps (app id, title, the window's own icon as pixels; no file parsed). `WindowGuard` gains the last front window that is not ours, and `give_back` uses it.
- **Writes:** `[ui]` keys through the ui module's own handle (live, as today); other sections through `Request::SetValues` to the kernel, which validates, saves, then lets a live module apply or restarts it. A burst of clicks is one write after `apply_ms`.
- **New settings:** `[ui]` `apply_ms` 400 (100–2000); `hold_ring` true; `mode_badge` true; `tips` true; `bar_hide` [] (ids: sizes, mode, word_menu); `lift_max` 30 (5–200) and `lift_window_s` 60 (10–600), the guard's lift-back cap; `settings_at` {} (the window's place). `[keyboard]` `side` true.
- **Changed:** `[selection] translate_to` "" now means "ask on the first Translate, with the user's languages as answers"; a malformed section `version` reads as the current one.
- **Tokens:** `shape.toml [settings]` (window, rail, slot, gap, footer, card and tile sizes); `icons.toml [settings]` (the 13 section icons, Advanced, Arrange, parts, apps, endings, folder) and `[system_key]` per host; colours reuse each theme's panel pairs, checked in `drawn/settings.rs`.
- **Texts (EN, FR, AR):** `i18n/settings/{en,fr,ar}.ftl`, one map per language keyed by section and key (`set-<section>-<key>` with `.hint`), the section names, controls and notes; the tray's `Settings` item; `key` gains per-host system-key names; user texts lose "Windows" where a neutral word works.

## Tasks
1. **Probe.** *Files:* a test in `kx-kernel`, a G8 note in `docs/research/`. *Test first:* a `[keyboard]` restart and a `[ui]` live apply, timed over the fake ports. *Implement:* measure; pick per module live or restart; record it. *Verify:* `cargo test -p kx-kernel desk_probe` passes and prints the times.
2. **Records.** *Files:* `docs/adr/0063-*.md` (Settings: page files, the desk, writes and restarts), `0064-*.md` (Settings takes focus and gives it back to the last front window), `0065-*.md` (key labels and texts per host); `ARCHITECTURE.md`, roadmap, spec §3.5, §3.6, §8.6. *Verify:* `cargo xtask tidy` passes.
3. **Desk and pages in the API.** *Files:* `kx-module-api/src/{settings.rs, settings/page.rs, ports/desk.rs, capability.rs, host.rs, ports/shortcut.rs}`. *Test first:* a page file parses and refuses an unknown key or kind; `arrange` keeps every id once; property: random ticks never lose or repeat an id. *Verify:* `cargo test -p kx-module-api`.
4. **Settings repair.** *Files:* `kx-settings/src/section.rs`, `file.rs`. *Test first:* a string `version` repairs each value alone; the file starts with the header line. *Verify:* `cargo test -p kx-settings`.
5. **Kernel desk.** *Files:* `kx-kernel/src/{desk.rs, kernel/control.rs, shared.rs, grants.rs}`. *Test first:* `try_value` answers as the file would; `set_values` saves once, then applies live or restarts; `set_enabled` explains `KeptOff`; a denied caller gets nothing. *Verify:* `cargo test -p kx-kernel`.
6. **Page files.** *Files:* `settings-page.toml` in `kx-ui`, `kx-kernel`, and each `kx-mod-*` with settings. *Test first:* every row names a real key; every Show or Advanced pick from the owner's review is present; Hide keys are absent. *Verify:* `cargo test --workspace page_rows`.
7. **Platform.** *Files:* `kx-platform/src/ui/{guard.rs, apps.rs}`, `kx-platform-windows/src/{window/focus.rs, front.rs, apps.rs, backdrop.rs}`, `kx-platform-fake`. *Test first:* the last front window skips ours; the layout reader skips our windows; the app list skips ours and cloaked ones; None clears the backdrop. *Verify:* `cargo test -p kx-platform-windows -p kx-platform-fake`.
8. **Guard cap.** *Files:* `kx-platform-windows/src/window/guard.rs`, `kx-ui/src/hub/face.rs`. *Test first (fake `Clock`):* past `lift_max` lifts in `lift_window_s`, the guard stops lifting and logs once. *Verify:* `cargo test -p kx-ui guard_cap`.
9. **Settings hub.** *Files:* `kx-ui/src/hub/settings.rs`, `hub/settings/*.rs` (view, ranges, ticks, apps, lists, debounce). *Test first:* the view JSON per section, page and language; a range found by trying steps; a tied row's hint; a burst of steps makes one request. *Verify:* `cargo test -p kx-ui settings`.
10. **Window, icon, focus.** *Files:* `kx-ui/qml/Settings{Window,Icon}.qml`, `bridges/settings.rs`, `cpp/winicon.h`, `App.qml`, `TrayMenu.qml`, `hub/tray.rs`, `tests/texts/windows.rs`. *Test first:* the window is spared and activating; Close gives focus back; the tray item and the gear key open it; a second open brings it forward. *Verify:* `cargo test -p kx-ui` and `qmltestrunner` on `tst_settings_window.qml`.
11. **Row parts.** *Files:* `kx-ui/qml/Set{Rail,Page,Row,Switch,Stepper,Choice,Foot}.qml`, the moved `Pager`, `PageButton`. *Test first:* every kind clicks right; − or + dims at an end; the pager is centred; no text cut in EN, FR, AR at scale 1 and 1.5. *Verify:* `qmltestrunner` on `tst_settings_rows.qml`.
12. **Look and languages.** *Files:* `Set{Themes,MiniBoard,LangKey}.qml`, `hub/look.rs`, `TopBar.qml`, `Plate.qml`. *Test first:* each card draws its theme live in light and dark; a pick saves `[ui] theme`; the palette button is gone. *Verify:* `qmltestrunner` on `tst_settings_look.qml`.
13. **Shortcuts and parts.** *Files:* `Set{Arrange,Parts}.qml`, `kx-mod-keyboard/src/{settings.rs, board/*.rs, face/*.rs}`, `TopBar.qml`, `WordLane.qml`. *Test first:* ticks number and Save writes `shortcut_pages`; the layer shows it at once; a hidden part frees room; `side = false` drops the side block from the board. *Verify:* `cargo test -p kx-mod-keyboard` and `tst_settings_parts.qml`.
14. **Lists.** *Files:* `Set{Apps,Endings,Langs,Features}.qml`, `kx-mod-selection/{langs.toml, src/*}`, `SelKey.qml`. *Test first:* apps tick-then-add; an ending is checked; Translate's badge and tip name the target; the first Translate asks with the user's languages; a feature shows why it is off. *Verify:* `cargo test -p kx-mod-selection` and `tst_settings_lists.qml`.
15. **Effects.** *Files:* `HoldRing.qml`, `Badge.qml`, `Tip.qml`, `hub/sound.rs`. *Test first:* `hold_ring`, `mode_badge` and `tips` off hide each; sounds follow their switches and volume. *Verify:* `qmltestrunner` on `tst_effects.qml`.
16. **Per-host labels and texts.** *Files:* `kx-mod-keyboard/src/legend.rs`, `icons.toml [system_key]`, `i18n/*.ftl`, a new `xtask` tidy rule F6. *Test first:* each host gets its own bottom-row names and icon; tidy refuses "Windows" in a user text outside a per-host key. *Verify:* `cargo xtask tidy` and `cargo test -p kx-ui texts`.
17. **Arabic text fixes.** *Files:* `kx-mod-layouts/src/settings.rs`, `logic/label.rs`, `kx-mod-keyboard/src/legend.rs`, `kx-ui/src/i18n/compose.rs`, `SpaceText.qml`, `kx-module-api/src/text.rs`. *Test first:* harakat do not count; one bad short name drops alone; short names and legends are cleaned; the space bar's two names read in the text's direction (`tst_order`'s 12 expected failures pass); search ignores ZWNJ and ZWJ. *Verify:* `cargo test -p kx-mod-layouts -p kx-ui` and `tst_order.qml`.
18. **Memory: measure.** *Files:* `tools/kx-gates/src/g8lang.rs`, `kx-gates-p13.toml`. *Implement:* a G8 variant that rotates en/fr/ar 30 times and reads commit, plus Arabic cold; run on the development PC only. *Verify:* `cargo run -p kx-gates -- g8 lang` prints the readings.
19. **Memory: fix.** *Files:* `kx-ui/src/bridges/ui/wake.rs`, `hub/texts.rs`, `hub/fonts.rs`, `ClipPanel.qml`, as the cause shows. *Test first:* a language change runs the give-back as a look change does; the clipboard panel's close gives back after `[ui]` delay. *Verify:* `g8 lang`: Arabic cold within 100 / 140 MB and 30 switches keep under 5 MB.
20. **Tips and tests.** *Files:* `KbWindow.qml`, `Guard.qml`, 71 lines in `qmltest/`. *Test first:* a tip after a look change shows on time (churn run with `frame_log`); `tst_churn` passes 20 loaded runs. *Implement:* fix the cause; move `waitForRendering` reads to `waitForPolish`. *Verify:* `qmltestrunner` on the whole folder.
21. **Hold step and leftovers.** *Files:* `kx-mod-mouse/src/settings.rs` (`HOLD_STEP_MS` beside `HOLD_MS`), theme nudges (`legend_2` in ET66, Dolch mark anchors, high-contrast dots). *Test first:* contrast checks in `drawn/` pass in all six variants and high contrast. *Verify:* `cargo test -p kx-theme`.
22. **Spike move.** *Files:* `spike/core/src/{panelcfg,pager,popspot}.rs`, `spike/qt-kb/{qml/{Panel,PanelList,PopButton,ThemeStrip}.qml, src/panel.rs, qmltest/tst_panel.qml}`, `docs/spike-move-map.md`, `tools/kx-gates/src/g7*.rs`. *Implement:* delete the moved parts; G7 aims at the Settings window without `LayoutMirroring`. *Verify:* `cargo build` of `spike/` and `g7 keyxtend` passes.
23. **Docs.** `docs/architecture/settings.md`, `ARCHITECTURE.md`, `docs/security/{kx-kernel,kx-ui,kx-platform-windows}.md`, the spec's "as built", `docs/items/P13.md`, the moved notes' item files, README, `CHANGELOG.md`, `docs/WORKLOG.md`.
24. **Review, manual check, done.** `kx-review` on every changed file, `kx-security-check`, `/code-review`, `/security-review`; `kx-windows-manual-test` with the owner; `kx-module-done`.

## Edge cases
1. A step the check refuses dims its button; a tied row names the other row.
2. A burst of −/+ clicks writes once; closing Settings mid-burst still writes.
3. A file value no choice matches shows "Custom" and is kept.
4. A section whose `version` is newer: its rows show read-only with a note.
5. A save that fails: the value holds for this run and the "not saved" notice shows once.
6. Settings closed while the front app is gone: focus goes to the next live window, never a stale one.
7. Settings in front: the keyboard keeps the language of the last app the user typed in.
8. A second Settings open, from the tray or the gear: the same window comes forward.
9. Side block hidden: the gear key is gone and the tray item opens Settings.
10. Arrange with no ticks: Save dims; ticks across pages keep their order.
11. An app that closes while listed in "Apps open now" is still added by its id.
12. An ending already listed, an invalid ending, and the 20th ending: each refused with its note.
13. The keyboard restarts while minimised after a `[keyboard]` change: the bubble comes back.
14. Arabic: texts read right to left in place; page numbers stay "1 من 2"; no control moves.
15. High contrast: Settings uses system colours only.
16. A feature kept off by a hidden run explains why and offers no switch.
17. The guard's lift cap reached: it stops lifting, logs once, and starts again after the window.
18. Harakat in a short name, and one bad short name among good ones.
19. Thirty en/fr/ar switches keep under 5 MB of commit.

## Security
- `EditSettings` is granted to `ui` alone; the desk refuses every other caller.
- Data classes: settings values (no typed text, no clipboard, no secrets); the logs name a key and its new value, never a list's items.
- Threats: a value out of range through the desk (validated as the file); a forged `Request` (in-process only); an app list leaking window titles to logs (titles never logged); a secret typed into Settings (Backup, Voice and Snip open their own panels).

## Manual Windows check
- Open Settings from the gear and the tray; its icon in the taskbar; focus back to the app on Close.
- Each section in the three themes, light and dark, EN, FR and AR; the pager centred.
- Arrange shortcuts and see the layer; hide each keyboard part; add scrcpy from the open apps and type in it.
- Translate shows its badge; an email ending added and offered after @.
- `g8 lang` and `g8` readings within budget; G7 on the Settings window.

## Done when
- The [Definition of Done](../../roadmap.md#definition-of-done-every-module-every-phase) holds, and the owner has run the manual check.
- `docs/items/P13.md` lists where every note went; FEATURES.md shows P13 `Done (v0.9)` and P14 `Ready`.
