# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- The Rust workspace and its lint rules (`rustfmt.toml`, `clippy.toml`, `deny.toml`).
- `cargo xtask tidy`, `dco`, `licences` and the `dist` stub.
- CI on Windows and Ubuntu, with Dependabot for Cargo and GitHub Actions.
- The licence, code of conduct and GitHub community templates.
- ADR-0012, recording the Inno Setup 7 installer decision.
- A README that describes the product, who it is for and how it differs.
- `cargo xtask dev-cert`, `dev-install` and `check-uiaccess`, for signed uiAccess test builds.
- ADR-0013: Qt 6 Quick with a Rust core draws every window, with the toolkit test round's results.
- ADR-0014 and `docs/spike-move-map.md`: the tested test-round code moves into the product, phase by phase.
- The kernel and module system (P2): module lifecycle, dependency order, event bus, capability-gated services, a settings store that repairs itself, and a redacted local log (ADR-0015).
- The Windows test tools `kx-gates` and `kx-target-window`, moved in from the toolkit test round.
- The keyboard core (P3): typing in English, French and Arabic from a no-focus uiAccess window, modifiers, key repeat and act on press, the Native, ET66 and Dolch looks, the bubble and the tray (ADR-0016 to ADR-0026).
- Mouse assist (P4): a still hold right-clicks, Grab drags and selects with clicks only, Shift or Ctrl + click, a ring and badge at the pointer, soft CC0 sounds, and a mouse hook that reinstalls itself (ADR-0027, ADR-0028).
- The scroll pad (P5): arrows and Stop that glide the window last pointed at, slow then fast, with its outline, a badge, stops at the end, a press or a limit, our open list paged, and a lone second click on Win that opens Start (ADR-0029).
- The shortcuts layer and Power key (P6): 37 shortcuts on pages the user arranges, named by meaning and sent by each platform's table, tips that name their keys, and the system's own power dialog (ADR-0031).
- Word prediction and emails (P7): five chips in the language in front from shipped word packs, learned words and emails sealed on this PC, `@@` for known emails, a lock in password boxes, and a menu to forget, pause or turn suggestions off (ADR-0032, ADR-0033).
- Clipboard history (P8): text, links, pictures and files copied in any app, newest first and sealed on this PC by day, with search that ignores accents and harakat, ticks across searches, Insert (n) to paste several copies together, pins, previews, Win+V from the keyboard, and pictures drawn by a separate low-rights helper (ADR-0034 to ADR-0036).
- Quick-fill (P9): a sealed notebook of saved values of any kind, one-click fills that never press Enter, search by name, label and shown value, Make one, Paste, a locked backup box kept up to date in the places you pick, Bring back, and a KeePass import through a low-rights helper (ADR-0038, ADR-0039).
- One data folder (P9): a run whose saves Windows would hide in another app's package says so and writes nothing, and a hidden copy found on a normal run can be deleted (ADR-0037).
- A panel's search takes the keys after a press on the panel, with its own caret, in Quick-fill and Clipboard history; one wheel notch turns one page (ADR-0040).
- The selection helper (P10): a strip of keys beside text selected in any app that tells its selection, with Copy, Cut, Paste and Translate by the kind of box, Paste after a click at a caret, and Translate that opens the site in the browser after a yes; no text is read before a click (ADR-0041).
- Voice typing on this PC (P11, part 1): the Dictation key and its bar with a live wave, ten local models through one engine with a default per language, a models folder the user picks with checked downloads, the processor or a checked graphics card, Compare models, a sealed history and optional recordings (ADR-0042 to ADR-0046).
- Cloud voice typing with your own key (P11, part 2): seven offered services (Groq, Lemonfox, OpenRouter, ElevenLabs, Gemini, AssemblyAI and a Custom address), each checked by the owner with their own key, a key Test that tells a management key apart, Paste at once, a Preparing state while a model loads, the gear that ends a dictation, and a graphics card check on a clip in the language in front (ADR-0047 to ADR-0052).
- Snip and screen recording (P12): the Snip key freezes the screens for a picture of a region, a window or the screen, or records a video with the microphone and the computer's sound off until switched on; a strip copies, edits or saves it through the system's Save dialog, a region's frame and the editor's Crop move by eight handles, a small editor marks up pictures, a video's strip plays it at the speed picked, and nothing is kept unless asked. OCR left v1 (ADR-0055 to ADR-0061).
- The Settings window (P13): opened by the side block's gear key or the tray, in the keyboard's language and theme, with a section per part, five rows a page, steppers, switches and choices, and each change applied after a short pause; the focus goes back to the last app at close (ADR-0063, ADR-0064).
- Settings' sub-pages (P13): Arrange shortcuts by ticks, Keyboard parts to hide top-bar parts or the side block (freed room shows more word chips), Apps that need real key presses from the apps open now, and Email endings.
- Theme cards in Settings' Look section, each keyboard drawn live in light and dark (P13).
- Sounds and effects switches for each sound, the hold ring, the pointer badge and the tips, which apply live (P13).
- Features and system (P13): a switch per feature that says why one is off, failed or waiting, with Try again, and Open my settings folder.
- Translate into (P13): 21 languages in their own names, the user's first; with none chosen, the first Translate asks with the user's languages, and the strip's Translate key shows the target's badge.
- Size tips that name the size, for example "Medium · 125 %" (P13).
- Key labels and texts per system: the bottom row and the system key take per-system texts and icons (P13, ADR-0065).
- The settings file opens with a line saying a value out of its range is put back to its default (P13).
- A key pressed in Settings, outside a text field, brings up a footer note that Settings works by clicking only (P13).
- Voice typing models (P13.5): Cohere Transcribe 2.0 and 2.0 Nano, Nemotron Unified 0.6B and Rumble-2-Flash on this PC, and Gemini Transcribe 1, Voxtral Small, Qwen-Audio and MAI 2.5 in the cloud, with a search line and provider chips on the Models page and Compare (ADR-0072).
- Compare reads five set texts per language, and its Summary adds up each model's results over the texts read (P13.5).
- Linux (P15): the keyboard on X11 and Wayland, with GNOME and KDE, and every feature but video recording: mouse assist, the scroll pad, shortcuts and the Power key, word suggestions, clipboard history, Quick-fill, the selection strip, voice typing, Snip's pictures and the sounds (ADR-0074 to ADR-0105).
- macOS (P15), not released: typing, shortcuts, the scroll pad, the Power key, clipboard history, word suggestions and Quick-fill, built and checked on GitHub's Macs until a check by hand.
- A page that tells what is different on each system, `docs/systems.md` (P15).
- A banner that says saved data stayed locked, with Try again, and one that says why a suggestion was not typed (P15).

### Changed
- Settings fits small screens and leaves out rows that do nothing on a system (P15, ADR-0105).
- The theme is chosen in Settings; the top bar's palette button is gone (P13).
- Settings shows the mock-up's own icons for Advanced, five sections and their features, the panel buttons and a feature's status, and a starting feature's loader turns (P13).
- Windows are made on first use: Settings at its first open, the banner, selection strip and dictation bar at their first show, all kept after, and Snip's at each snip, freed after (ADR-0068).
- Settings' text, the Look page's previews and the clipboard titles draw by distance field with grey edges, which costs far less memory (ADR-0069).
- Version 1's budgets: a start within 800 ms, idle memory within 130 / 170 MB and idle CPU within 0.5 %, with the old figures kept as goals (ADR-0070).
- A malformed section version in the settings file repairs each value alone instead of resetting the section (P13).
- The licence: KeyXtend is now view only, all rights reserved, and the app is sold under its own user licence (ADR-0030). Versions published before keep the GPL-3.0-or-later.
- `[ui] frame_latency` defaults to 0, so a window shown again draws at once (ADR-0061).
- The voice engine is transcribe-cpp 0.6.0, and Cohere Transcribe 2.0 Nano is the default model in every language it knows but French, which keeps Parakeet (P13.5).

### Removed
- The Slint and Tauri prototype keyboards from the toolkit test round.
- The toolkit test round's mirrored Arabic panel; G7 now types Arabic in the Settings window (P13).
- Lemonfox and the hidden OpenAI, Mistral, Together and DeepInfra voice services (P13.5, ADR-0072).
- Gate G26 (German, Russian, Hebrew and Persian) from CI, as the app is tested in English, French and Arabic only (P13.5).

### Fixed
- The window guard: Windows can ignore a lift while saying yes, so a window still out of the topmost band now goes up alone.
- A word chip tapped just as the keyboard repeated its typing mode, or Quick-fill repeated its emails, was dropped; an unchanged answer now keeps the chips' round.
- Quit always ends the app, and a new start ends a copy stuck after Quit instead of waiting for ever (ADR-0067).
- Memory a language change, the clipboard panel's close, Settings' close or a snip's end freed now goes back to the system (ADR-0066).
- Arabic: short names count letters without harakat and one bad name no longer resets the map, legends and short names lose hidden marks, the space bar shows its two names in the right order and fits its room, and search ignores ZWNJ and ZWJ (P13).
- With Settings in front, the keyboard keeps the language of the app the user types in (ADR-0064).
- A program that keeps dropping our windows out of the top band can no longer hold the guard in a loop (ADR-0064).
- The idle keyboard used about 2 % of a core, as Snip's hidden record bar kept its dot pulsing; the dot now pulses only while shown (P13).
- High contrast lights the language and page dots in the system's Highlight colour, and ET66's corner legends keep 4.5:1 (P13).
- Making a window while the app runs could crash it, as Qt's step-by-step garbage collection could free a new window's parts; each collection now runs whole (P13, ADR-0071).
- Settings: a refused change's note no longer comes back at the next open, another section's note stays after a write, Add (n) past the limit names both the apps left out and the full list, a number with no value still names its ends, and the email endings count reads "Endings: 1 of 20" (P13).
- The pointer badge hides over the Settings window as over the keyboard's other windows, and a window dropped during the guard's pause is lifted back even when the window told of the drop went meanwhile (P13).
- Paste at once no longer waits after a copy the keyboard made itself, and dictations never reach the clipboard history (P13.5, ADR-0073).
- The Voice panel keeps its place and size while dictating (P13.5).

### Security
- serde_json moves to 1.0.157 for RUSTSEC-2026-0649, 0650 and 0659, and the yanked serde 1.0.229 and pin-project-lite 0.2.17 move to 1.0.230 and 0.2.19 (P13).
