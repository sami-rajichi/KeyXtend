# Roadmap

We build **one module at a time**. A module is finished only when it meets the Definition of Done below.

- Each phase starts with its own implementation plan in `docs/superpowers/plans/`, written with the `kx-plan` skill (steps only, no code).
- Phase N is item **PN** in `docs/FEATURES.md`. Start one with `/kx-feature PN`.
- Phases run in the order below: P13.5 follows P13, and P15 comes before P14, so the release is last (owner, 2026-12-10).

Versions are pre-1.0 until the Windows feature set is complete.

## Definition of Done (every module, every phase)

1. **Spec:** the module's section in the design spec is current. Any change of direction gets an ADR.
2. **Tests:**
   - unit tests for all logic;
   - property tests for every state machine or parser;
   - Qt Quick Test checks for every QML view (controls found by accessible name);
   - edge cases listed in the plan are all covered.
3. **Security:** `docs/security/<module>.md` is filled in using the `kx-security-check` skill: threat list, capabilities, data classes, what is logged, IPC inputs. Findings are fixed or tracked.
4. **Quality gates green:**
   - `cargo fmt --check`;
   - `cargo clippy --all-targets -- -D warnings`;
   - `cargo test --workspace`;
   - `cargo deny check`;
   - `cargo audit`;
   - `cargo xtask tidy`.
5. **Accessibility:**
   - every action works with short left clicks only (ADR-0008);
   - every control has an accessible role and label;
   - contrast is ≥ 4.5:1 in light and dark.
6. **Manual Windows check:** the module's checklist has been run on a real Windows 11 PC and saved in `docs/test-reports/`.
7. **Review:** `kx-review` passes on every changed file (no hardcoded values, short texts, small files). `/code-review` and `/security-review` have run, and findings are resolved.
8. **Docs:** the user-facing README section and `CHANGELOG.md` are updated. There is a `docs/WORKLOG.md` entry (timestamp + 3–4 sentences).

---

## Phase 0 — Foundation (repo, CI, rules)

**Output:** an empty but strict workspace.

- `git init` in the project folder. Create the GitHub repo and remote only after the owner's yes; then protect `main` and add a DCO check.
- Workspace `Cargo.toml`, `rust-toolchain.toml` (pinned stable), `deny.toml`, `rustfmt.toml`, `clippy.toml`.
- `xtask`: `tidy` (enforces the ARCHITECTURE.md invariants), `licences`, `dist` (stub).
- CI (GitHub Actions on `windows-latest` and `ubuntu-latest`): fmt, clippy, tests, cargo-deny, cargo-audit, tidy, Dependabot for Cargo and Actions, secret scanning.
- Files: `LICENSE` (after decision D2), `THIRD_PARTY.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `.github/CODEOWNERS`, and issue/PR templates.
- Choose the installer tool after a licence check (spec D8).

## Phase 1 — Toolkit test round (branch `spike/toolkits`) — done 2026-09-29

**Purpose:** prove the risky parts and choose the UI toolkit by measurement (ADR-0011).

**Result:** Qt 6 Quick with a Rust core draws every window (ADR-0013, with every gate's numbers). The tested code is kept and moved into the product phase by phase (ADR-0014, `docs/spike-move-map.md`).

- **Candidates.**
  - Qt 6 Quick with a Rust core (cxx-qt) and Slint 1.18 build the same small test keyboard.
  - Tauri runs only G2, G3 and the memory part of G8.
- **Run once.** Gates marked "core" test the shared Rust core, so they run once. Every other gate runs per toolkit.
- **Stages** (decided 2026-09-27), each ending with a Pass/Fail checkpoint:
  - 0: tools and the dev certificate;
  - 1: deal-breakers G1–G6, G17, G18;
  - 1b: feature probes G19–G25;
  - 2: looks, speed and accessibility G7–G13;
  - 3: soak G14;
  - 4: other systems G15, G16, G26;
  - 5: results (ADR-0013) and cleanup.
- **Early stop.** A toolkit that fails a must-pass gate stops there: G2–G4, G7–G16, and the window parts of G19, G22, G23 and G24.
  - A failed core gate is a design finding for both toolkits; it never eliminates one.
  - Known OS walls (GNOME Wayland) are recorded, not counted as a fail.
- **Machines.**
  - The development PC, normally and in **weak mode**: a cheap 4 GB laptop (Celeron N4020 class), imitated as 2 cores at about 30 % speed, 4 GB and software rendering.
  - GitHub's macOS, Ubuntu and Windows machines.
  - A Linux virtual PC on D:.

| Gate | Pass condition |
|---|---|
| G1 Typing (core) | 1,000 random EN/FR/AR characters, including `لا`, harakat and AltGr symbols, arrive intact in Notepad, Word, Chrome, Windows Terminal, and our CI test window |
| G2 No focus | 1,000 clicks on keys; the target app keeps focus and its caret every time |
| G3 Top band | The signed, Program Files, uiAccess build, started by a standard user, stays above the Start menu, Search and Task Manager |
| G4 Admin windows | Types into an elevated window (for example an admin PowerShell). Record whether this needs anything beyond uiAccess |
| G5 Hold engine (core) | With Right-click on, over normal windows by the gate and over an admin window in the owner's hands-on check: short clicks and drags are unaffected, a 1.5 s still hold becomes a right-click, and the hook never times out |
| G6 Scroll (core) | Scrolls up and down in a long Notepad text, a Chrome page and an Explorer list, and left and right where the content overflows sideways (always in Chrome), using the last point outside the keyboard as the target. Word was dropped, as its sign-in and subscription windows block every test (owner, 2026-10-16) |
| G7 Arabic UI | Joined legends, `لا`, harakat on ◌ (Rubik for Dolch, with Noto Sans Arabic as fallback), a panel whose Arabic text reads right to left in place (ADR-0020), and an Arabic text field whose caret moves correctly |
| G8 Budgets | Spec §10 targets on the development PC and in weak mode, with v1's limits (ADR-0070): a cold start within 800 ms (1600 in weak mode), idle CPU within 0.5 %, and after a warm-up, and again after a sweep over every key with a mouse mode on (ADR-0028), at most 130 MB of private working set and 170 MB of private commit; spec §10's 500 ms and 100 / 140 MB stay goals. Memory stays flat while tips, the language list and themes in Settings come and go (churn, ADR-0021), judged on the last 20 of 40 rounds. One run has the Arabic layout in front. From P7, a typing churn (`g8 predict`) types `[g8_predict]` words of one language through the product's chips after a warm-up, and private memory grows at most `[g8] churn_growth_mb`. Its growth with every language in turn, and the idle predict memory against the owner's accepted figure, are readings, never a fail. Frame times measured with PresentMon; a pressed key lights up within the next frame at the median and one refresh later at worst, as Windows' On-Screen Keyboard (ADR-0025) |
| G9 Window flags survive | No-focus, tool-window and topmost flags stay set after hide/show, a topmost toggle, a click-through toggle and a resize |
| G10 Screen readers | Narrator and NVDA read and activate every key. Each key is also hit-tested at its centre, as Narrator's mouse mode reads what is under the pointer, and must be found there |
| G11 DPI | 100 %, 150 % and the largest scale Windows offers on the development PC's one screen (175 % at 1920×1080) keep the size and sharpness. The move between mixed-DPI monitors is checked by beta testers in P14 |
| G12 Overlay | The pointer ring runs at 60 Hz without dropping clicks underneath it |
| G13 Themes | Native Adaptive in light and dark matches the mock-up side by side and follows the system accent, dark mode and high contrast live. Two frosted-glass tricks are tried on the inactive window; otherwise the plate is solid. A sampler row of ET66 and Dolch keys (colour marks, LED, pressed inset) matches the mock-up |
| G14 Soak | 4 hours of automatic typing, both keyboards in the same session: memory does not grow and nothing crashes |
| G15 macOS and Linux, automatic | On GitHub's macOS and Ubuntu machines the test keyboard builds, stays on top and never takes focus |
| G16 Linux, hands-on | In the Linux virtual PC (GNOME and KDE, Wayland and X11): stays on top without focus, types, and scales at 125/150 % |
| G17 Grab (core) | Click, move, click drags a file in Explorer and selects text in Notepad, Word and Chrome. Esc cancels, and the button is never left pressed |
| G18 Modifier + click (core) | Shift+click extends a selection in Notepad and Chrome; Ctrl+click selects several files in Explorer |
| G19 Selection helper | A selection in Notepad and Chrome is noticed without copying it (core). On the product, the selection strip shows without taking focus in Notepad, Chrome, Windows Terminal and the console: Copy, Cut and Paste work, a page shows no Cut, a terminal takes keys that never stop its program, a caret shows Paste, and Translate asks once; its real open is in the owner's manual check |
| G20 Clipboard (core) | Every copy is seen; copies marked "exclude from history" are skipped; one click pastes an older entry into Notepad and Word |
| G21 Password fields (core) | Focus in a password box is flagged in Chrome and in a Win32 password field; normal fields are not flagged |
| G22 Voice | The mic records in a separate worker process (core); the voice bar never takes focus. Each language's default model in the models table transcribes its check clip through transcribe.cpp; its speed is recorded normally and in weak mode |
| G23 Quick-fill | Quick-fill's Both types a test user, a Tab and the password into a login page from the no-focus keyboard; nothing reaches the clipboard and no Enter is sent |
| G24 Snip | The capture overlay covers every window; a region is picked by click, move, click; the image matches the region at 125 % |
| G25 Language and shortcuts (core) | The language key also switches the target app's input language; the shortcuts layer's Copy, Paste, Undo, Copy all and Switch app, Win+V and the Power key's dialog (always cancelled) work from the keyboard |
| G26 Other languages (core, GitHub Windows) | German, Russian, Hebrew and Persian labels match their layouts and their text arrives intact. The Japanese IME part (key presses produce 日本) moved to F16. Out of CI since 2026-12-12: the owner tests English, French and Arabic only, and the gate's code stays in `kx-gates` |
| G27 Word prediction (P7) | With learning paused, each case in `kx-gates-p7.toml` `[g27]` (one per language: EN, FR and AR) is typed by the product's keys in the test window and its first chip picked; the box then holds the typed text less the prefix, the word and its script's gap. Edge 6: after a click moves the caret with the mouse module off, a pick types nothing |

**Decision rule:** ADR-0011. **Kept:** `cargo xtask dev-cert`, `dev-install` and `check-uiaccess`, and the spike code (ADR-0014). **Deleted:** screenshots, logs, scratch scripts and virtual PCs. The owner decides when the test certificate and the Program Files test install go.

**Gates not run in the round** move to the phases that build their parts: G8, G9, G10, G11, G13 (live following, frosted glass) and G26 to P3; G14 to P14; G15 and G16 to P15, or G15 earlier once the Qt keyboard builds on macOS and Ubuntu (it needs the owner's yes to push).

## Phases 2–13 — Move and harden

- Each phase first moves its spike parts, listed in `docs/spike-move-map.md`, into the product crates.
- Moving means fitting each part to the architecture, not copying it: ports, settings schema, theme tokens, translation files, and the full Definition of Done.
- The move deletes the spike copy in the same commit, and the phase's gates in `tools/kx-gates` are aimed at the product app.
- After the move, the phase hardens, optimises and completes the feature to the spec.

## Phase 2 — Kernel and module API — v0.0.x

- Crates: `kx-module-api`, `kx-kernel`, `kx-settings`, `kx-platform`, `kx-platform-fake`, `kx-test-support`.
- **Moves in:** the test tools (`tools/kx-gates`, `tools/kx-target-window`) and test helpers; the settings loader and clock serve as models; the Slint and Tauri faces are removed (move map, P2).
- Covers: lifecycle state machine, event bus (notify and intercept), service registry, capability grants, settings migrations, `Redacted<T>`, tracing with a redaction layer.
- **Edge cases:**
  - a module fails during start;
  - dependency cycle;
  - a missing required service;
  - a capability that was not granted;
  - a settings file that is corrupt or from a newer version;
  - a stop order in which dependents stop first.

## Phase 3 — Keyboard core — v0.1 "it types"

- `kx-mod-layouts`: reads installed layouts, label tables for EN/FR/AR, `ToUnicodeEx` with flag 0x4; the list, step and pick, and short names (`[layouts] short`).
- `kx-mod-keyboard`: key model (§4.1) with the side block dimmed until its phases, modifiers kx-style (§4.4), Caps, the language key (Carousel, Cycle or List), panel key routing for the language list, size and place per screen DPI, and the face the UI draws.
- `kx-platform-windows`: `SendInput` Unicode + VK, `dwExtraInfo` tag, the key-press route for `key_apps`, the no-activate topmost window and its guard, per-monitor DPI v2, the system look, backdrops, one running copy and the tray icon.
- `kx-theme`: all three themes' tokens from the spike, the look view, WCAG contrast and the high-contrast palette, with no Qt (ADR-0016).
- `kx-ui` (Qt Quick, ADR-0013): the keyboard view in all three themes (light + soft dark), top bar with a theme button (a trial, dropped in P13 for Settings' Look section), sun/moon, move (click, move, click), resize, minimise to bubble, size S/M/L plus steps, tips, the notice banner, the tray menu, and EN/FR/AR texts in the keyboard's language (ADR-0017, ADR-0020).
- `apps/keyxtend`: the app over the kernel and Qt, with the log, the panic hook, `--show` and `--quit`, and a hardened Qt start for the uiAccess build.
- **Moves in:** the keyboard, layouts, window guard, theme and Qt face parts of the spike (move map, P3).
- **Gates to pass here:** G8 budgets (development PC and weak mode), G9 window flags, G10 Narrator and NVDA, G11 DPI, G13 live following of accent, dark mode and high contrast plus the frosted-glass tries, G26 other languages. G1–G4 and G25's language part run on the product.
- **Remembers its state:** size, position, theme, light or dark and mode survive a restart or shutdown (`kx-settings`); the bubble sits in a bottom corner of the screen.
- `kx-crypto` moved to P8, its first user (owner, 2026-09-29).
- **Edge cases:**
  - modifiers + AltGr on AZERTY; AltGr on a layout without AltGr acts as Right Alt;
  - Arabic shifted harakat shown on ◌ and typed bare; `لا` types two code points;
  - a layout added or removed while running;
  - an app listed in `key_apps` gets key presses in its own layout (the answer to a target that drops `VK_PACKET`);
  - a saved place on a missing or mixed-DPI screen comes back on screen, sized for that screen;
  - moving the keyboard off-screen stops at the screen edge;
  - a key click while a modifier is held in "Stay held" mode keeps it held;
  - a dead key, then Space, an unrelated letter or a language switch;
  - only one layout installed: the language key stays still and says so;
  - a second launch shows the running keyboard, and `--quit` ends it;
  - a locked settings file; a log file that cannot open (the run logs to standard error and says so once);
  - a UI language other than EN, FR or AR falls back to English;
  - high contrast on: system colours only, with a hover outline.

## Phase 4 — Mouse assist — v0.2

- `kx-mod-mouse`: the hold engine (§5.1) with a fake clock; Right-click toggle; Grab for drag-drop and text selection; modifier+click.
- Overlay: the ring and burst in a click-through Qt window (proven by G12), and the badge. Sounds (CC0 recordings, `THIRD_PARTY.md`).
- **Health monitor:** detects when Windows removes the hook and reinstalls it.
- **Edge cases:**
  - press on our own window;
  - press → move 6 px vs 8 px;
  - release exactly at T;
  - a second button pressed during Pending;
  - the app crashing while a Grab has the button latched;
  - a hold over an admin window;
  - the target app hanging;
  - Esc during a carry;
  - switching mode during Pending.

## Phase 5 — Scroll pad — v0.3

- `kx-mod-scroll`: the two-speed controller, its stops and target tracking, over the OS-neutral `ScrollTarget` port; the outline and badge in `kx-ui`.
- Windows: small wheel steps posted to the target, or sent while the pointer is on it; UI Automation finds, reads and falls back (ADR-0029).
- **Edge cases:**
  - the target closes while scrolling;
  - the target is not scrollable;
  - the end of the content is reached;
  - direction switches;
  - scrolling our own paged lists;
  - a press outside our windows, and the 2-minute limit;
  - the target app hangs;
  - the pointer never left the keyboard since the start.

## Phase 6 — Shortcuts layer and Power — v0.3

- The shortcuts layer: 37 shortcuts on pages the user arranges, mapped per OS (ADR-0031); the Power dialog. Win+V routing moved to P8 (owner, 2026-10-23).

## Phase 7 — Word prediction — v0.4

- `kx-mod-predict` (spec §6, ADR-0032): word lists and word chains (n-grams) seeded from wordfreq, Wikipedia and Tatoeba (separate files), the learner, `@` domains, `@@` emails, the chips and their menu.
- `kx-crypto`, now with its first user here (moved from P8, owner, 2026-10-24): the learned words are encrypted.
- Password-field detection with UIA `IsPassword`, and the few words before the cursor read through UIA.
- **Edge cases:** mixed scripts in one word, an RTL caret, a very long token, learning off in password fields, "forget word", a click in the middle of a word, an `@@` already in the text, a layout switch mid-word, a chip picked while Ctrl is latched, a damaged learned-words file.
- **Gates to pass here:** G21 on the product (no chips in a password box), G27 word prediction, and G8 with its predict part.

## Phase 8 — Clipboard history — v0.5

- `kx-mod-clipboard` plus the `media` worker (thumbnails), over `kx-crypto` (built in P7).
- The encrypted store in day folders, retention, the size and disk limits, exclusion markers, the paged panel with search and a preview page, tick-then-Insert, pasting files and images, and the history shortcut (a setting, moved from P6). Spec §7 has the owner's decisions (2026-10-30).
- **Edge cases:**
  - a 200 MB image (not kept, with a note);
  - 10,000 entries in a settings file (the limit is 5,000);
  - a password-manager copy (must be skipped);
  - a file reference whose file was later deleted (the entry leaves);
  - two paste targets (Insert goes to the app in front at that moment);
  - a nearly full drive, a day folder deleted by hand, and the day changing while the app runs;
  - the media worker crashing, hanging or sending bad pixels.

## Phase 9 — Quick-fill vault — v0.6

- First, one data folder: a run whose saves would be hidden saves nothing, and hidden copies are offered for deletion (ADR-0037).
- `kx-mod-vault`, shown as Quick-fill: a sealed notebook of entries with fields of any kind, one-click fill with no unlock step, a locked backup box kept up to date with memory checks, and KeePass import (ADR-0038, design `2026-11-01-quick-fill-design.md`).
- **Edge cases:**
  - a hidden run and a hidden copy;
  - a corrupt notebook or box;
  - a wrong import format or backup password;
  - a backup place gone, or holding another computer's box;
  - filling while the focus changes.

## Phase 10 — Selection helper — v0.6

- Selection chips (ADR-0041, [design](superpowers/specs/2026-11-07-selection-chips-design.md)): keycaps for Copy, Cut, Paste and Translate on a selection found by UI Automation events, with no text read and no gesture fallback; Paste at a caret just clicked into; no Ctrl+C probing.

## Phase 11 — Voice typing — v0.7

- `kx-mod-voice` plus the worker's `voice` and `fetch` jobs (ADR-0042 to ADR-0046, [design](superpowers/specs/2026-11-10-voice-typing-design.md)).
- Part 1, on this PC: the Dictation key and its bar with the live wave, ten local models through one engine with a default per language, the models folder and checked downloads, the processor or a checked graphics card, Compare models, history and optional recordings.
- Part 2, after part 1 is merged: cloud services with the user's own key ([design](superpowers/specs/2026-11-10-voice-cloud-design.md)).
- **Edge cases:**
  - no microphone;
  - the microphone is in use;
  - a 10-minute dictation;
  - only silence;
  - a network failure mid-upload;
  - a model file that fails the hash check;
  - the user cancels while transcribing.

## Phase 12 — Snip and screen recording — v0.8

- `kx-mod-snip` plus the worker's `record` and `pick` jobs in `kx-platform-record` (ADR-0055, ADR-0056, [design](superpowers/specs/2026-11-23-snip-design.md)).
- One click on Snip freezes the screens. Region, Window and Full screen take a picture; Video region and Video full screen record, with the microphone and the computer's sound each one click away.
- A keycap strip copies, edits or saves, and plays and speeds a video (ADR-0060); a small editor for pictures with eleven tools, undo and redo; the system's Save dialog; the Snip panel. The keyboard waits as its bubble and is in a capture only when asked.
- Out (owner, 2026-11-23): OCR (ADR-0055), pin on screen, scrolling capture, a timer for pictures, drawing on, trimming or pausing a video, GIF and auto-save.
- **Edge cases:**
  - closing a snip that was neither copied nor saved;
  - the drive running low, or the longest video reached, mid-recording;
  - no microphone, or a Windows N edition without Media Foundation;
  - the worker dying mid-recording;
  - a part across two screens of different scaling;
  - Arabic text in the editor.

## Phase 13 — Themes, settings, i18n — v0.9

- The Settings window and P13's hardening (ADR-0063 to ADR-0071, [design](superpowers/specs/2026-11-28-settings-design.md)); where the design differs from the lines below, it wins.
- G8's v1 limits come from P13's live runs (ADR-0070), and `g8 lang` measures language switches, the first look change and the clipboard panel's give-back.
- ET66 and Modern Dolch (light + soft dark): built in P3; here the theme choice moves into Settings.
- The complete settings window (paged, steppers): a separate window with its own icon, in the keyboard's language, carrying each theme's character as strongly as the keyboard does (owner, 2026-09-29).
- The paged list panel rebuilt to the full mock-up design.
- The quick settings strip (theme, light or dark, size), shown only when asked: out (owner, 2026-11-28). "Reset size" and the bubble corner in Settings.
- UI translations in EN/FR/AR; the settings window's Arabic text reads right to left in place (ADR-0020).

## Phase 13.5 — Voice typing models — v0.9.5

- New and replaced dictation models for P11's voice typing, plus one more change the owner names in its session; notes in `docs/items/P13.5.md`.
- Decided on 2026-12-10 ([design](superpowers/specs/2026-12-10-voice-models-design.md), [plan](superpowers/plans/2026-12-10-phase-13.5-voice-models.md)): engine 0.6.0, new local and cloud models, five services dropped, and a search line with provider chips on the Models page and Compare.
- Every model passes `kx-licence-check`, and only models the owner can test by hand ship.

## Phase 15+ — macOS, then Linux

- macOS: `kx-platform-macos` (NSPanel, CGEventTap, CGEventPost, Keychain).
- Linux: `kx-platform-linux` (X11 first; Wayland through the RemoteDesktop portal and LayerShellQt; GNOME's own secondary click).
- G15: on GitHub's macOS and Ubuntu machines the keyboard builds, stays on top and never takes focus.
- G16: in a Linux virtual PC (GNOME and KDE, Wayland and X11) the keyboard stays on top without focus, types, and scales.

## Phase 14 — Release pipeline — v1.0 (Windows)

- G14 soak: 4 hours of automatic typing; memory does not grow and nothing crashes.
- A tag triggers CI:
  - deny, audit;
  - `cargo auditable build --release`;
  - CycloneDX SBOM;
  - the installer;
  - `actions/attest`;
  - SHA-256 checksums;
  - a GitHub Release.
- Sign releases with a paid signature, as the free SignPath route needs an open-source licence (ADR-0030): Azure Artifact Signing, a certificate authority or the Microsoft Store. Until then: unsigned releases with a clear README.
- winget manifest; Scoop Extras.

## After v1.0

New features F1–F16 are listed and numbered in `docs/FEATURES.md`. Start one with `/kx-feature F<n>`.
