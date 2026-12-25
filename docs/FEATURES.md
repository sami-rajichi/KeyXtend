# KeyXtend — build list

Work happens one item per session. Each item's notes and saved ideas are in `docs/items/<id>.md`. To start an item, type its command in Claude Code, for example `/kx-feature P3` or `/kx-feature F2`. Claude then asks its questions, writes a plan (no code), builds it test-first, reviews it and records it.

**Status values:** `Ready` · `Waiting` (on the items under Needs) · `In progress` · `Done (vX.Y)`.

## Part 1 — Version 1.0 (Windows), in order

These are the roadmap phases (`docs/roadmap.md`), in the order they run. Each one needs the one above it; P15 runs before P14, so the release comes last (owner, 2026-12-10).

| # | What | Status |
|---|---|---|
| P0 | Foundation: repo, CI, rules, licence files | Done (v0.0.0) |
| P1 | Toolkit test round: Qt vs Slint, quick Tauri check; prove the risky parts (gates G1–G26). Qt chosen (ADR-0013); the tested code moves into P2–P13 (ADR-0014) | Done (2026-09-29) |
| P2 | Kernel and module system; moves in the test tools and helpers, with the settings loader and clock as models | Done (2026-09-29) |
| P3 | Keyboard core: typing EN/FR/AR, modifiers, Native theme, window | Done (v0.1) |
| P4 | Mouse assist: Right-click hold, Grab, ring and sounds | Done (v0.2) |
| P5 | Scroll pad | Done (v0.3) |
| P6 | Shortcuts layer and Power key | Done (v0.3) |
| P7 | Word prediction and emails | Done (v0.4) |
| P8 | Clipboard history | Done (v0.5) |
| P9 | Quick-fill (vault) and one data folder | Done (v0.6) |
| P10 | Selection helper | Done (v0.6) |
| P11 | Voice typing ([design](superpowers/specs/2026-11-10-voice-typing-design.md)) | Done (v0.7) |
| P12 | Snip and screen recording | Done (v0.8) |
| P13 | ET66 and Dolch themes, settings window, EN/FR/AR interface | Done (v0.9) |
| P13.5 | Voice typing models: new and replaced dictation models | Done (v0.9.5) |
| P15 | macOS, then Linux | Done (v0.9.9) |
| P14 | Release pipeline and v1.0 | Done (v1.0) |

## Part 2 — New features after v1.0

F1–F12 were chosen on 2026-09-26 and F13–F16 on 2026-09-27, to be added one by one after v1.0 works well. The product owner can reorder them or add F17 and beyond. Part 1 is done, so an item is ready as soon as its needs are.

| # | Feature | What it does | Needs | Size |
|---|---|---|---|---|
| F1 | **Camera head control** | Move the pointer with your head and click with a face gesture (smile, raised eyebrows); webcam only, free and on your PC. | P4, v1.0 | Large |
| F2 | **AI voice control** | Voice commands such as "open Chrome", "scroll down", "right-click" or "delete last word", using local speech models plus a command list. Later, an optional small local AI for free-form requests. | P11 | Large |
| F3 | **Zoom-to-click** | Point near a tiny button, a magnified view appears, and you click inside it. | P4 | Medium |
| F4 | **More click types** | Double-click and middle-click hold modes, and a "repeat last action" key. | P4 | Small |
| F5 | **Quick system panel** | Volume, brightness, Wi-Fi, night light, plus window snap, switch and minimise, all in one paged panel. | P6 | Medium |
| F6 | **Snippets and macros** | One click types a saved text (signature, address) or runs a saved key sequence. | P3, P9 | Medium |
| F7 | **Per-app profiles** | Language, size and modes change automatically for each app. | P3 | Medium |
| F8 | **Read aloud + translate** | Reads selected text aloud and translates between EN, FR and AR with free local models (licences checked first). | P10 | Medium |
| F9 | **Emoji and harakat panel** | Paged emoji, symbols and Arabic diacritics, five rows at a time. | P3 | Small |
| F10 | **Mouse grid** | Reach any point on screen by picking grid squares, useful when the pointer is hard to aim. | P4 | Medium |
| F11 | **Voice dataset export** | Export your own voice and text pairs, with your consent, to improve recognition of your voice later. | P11 | Small |
| F12 | **Plugins** | Other developers can add features safely through sandboxed WASM plugins with permissions. | v1.0 | Large |
| F13 | **Hover to type** | A key types when the pointer rests on it for a set time, like osk.exe's hover mode. | P3, v1.0 | Small |
| F14 | **Switch scanning** | A highlight moves through rows and keys; one switch or click picks the highlighted one. | P3, v1.0 | Medium |
| F15 | **Number pad and navigation panel** | An optional panel with a number pad, Home, End, PgUp, PgDn, Insert and F-keys. | P3, v1.0 | Small |
| F16 | **Chinese, Japanese and Korean input** | An IME mode that sends key presses instead of characters, so the Windows IME can build the text. | P3, v1.0 | Medium |
| F17 | **Add your own voice model** | Install a speech model that is not in the list, with its fingerprint, memory needs and licence checked. | P11 | Medium |
| F18 | **Lighter for longer** | Find what keeps memory growing, run hours of typing on Windows and Linux, and shorten the start and each key press. | v1.0 | Medium |
| F19 | **The Microsoft Store** | A second way to get KeyXtend on Windows: no warning, updates by the Store, without the full powers. | v1.0 | Medium |
| F20 | **KeyXtend on the Mac** | A Mac package with its icon and permission texts, and a checklist for a friend's test on a real Mac; then 1.0.1 for macOS. | v1.0 | Medium |

**Adding your own idea:** say "add a feature: …". Claude adds it as the next F-number with a one-line description, its needs and its size.

**Improving an item:** say "idea for P13: …" in any session. Claude saves it in `docs/items/P13.md` and carries on; later, `/kx-feature P13` builds the saved ideas in their own session.
