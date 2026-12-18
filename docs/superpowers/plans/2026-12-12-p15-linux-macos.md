# P15 — Linux, macOS and Settings on small screens

## Goal
- KeyXtend runs on Linux (X11 and Wayland, GNOME and KDE), and only the features the owner tested by hand ship there.
- macOS gets its adapter as far as GitHub's Macs can build and test it, for a hands-on check on a real Mac later; Settings fits any work area. ([FEATURES](../../FEATURES.md) P15, [item](../../items/P15.md))

## Scope
- In: the cloud suite flake and P14's release ideas (done first).
- In: Settings fits the work area at every scale, on every system (P15's must-fix).
- In: `kx-platform-linux` with every port; the app, `kx-ui` with Qt and the Quick tests on Linux; a Linux stage.
- In: G16 in two virtual PCs (five sessions); Linux budgets against ADR-0070.
- In: macOS on CI (G15's build half) and a fit report, `docs/research/2026-12-12-macos-fit.md`.
- In (owner, 2026-12-12): `kx-platform-macos` with the core ports, built and tested on GitHub's Macs; it ships nothing until a hands-on check on a real Mac.
- In: the system key's drawings on macOS and Linux (ADR-0078).
- Out: Linux packages and the install command (P14), macOS signing and notarization (P14), Flatpak, other distros.

## Design notes
- **Settings fit:**
  - The hub's Settings place answers a size with the place: the token size cut to the work area less `edge_px`, never under `least_px`.
  - The page tells the hub how many slots fit at `slot_least_px` or more (`fit`). The hub pages Settings rows by the smaller of `[ui] page_rows` and that fit.
  - The rail keeps one column; its 13 buttons already share its height.
  - New tokens: `[settings] least_px = [640.0, 400.0]`, `edge_px = 8.0`, `[settings.page] slot_least_px = 48.0`. No new setting or text.
- **Sessions:** `kx-platform-linux` reads the session once (`Session`): X11 or Wayland, and GNOME, KDE or other, from the environment.
- **Windows:** every Qt window goes through X11, natively on X11 or through XWayland on Wayland (the app picks Qt's `xcb`). One window route serves both desktops.
  - The guard (`WindowGuard`) keeps "above", no input hint and skip-taskbar on, and raises our windows again after other above windows.
  - LayerShellQt is KDE's fallback only if KDE's hands-on check fails; a new ADR then.
- **Typing (`InputInjector`):**
  - X11 sessions use XTest. A character outside the keymap borrows a spare keycode for one press, then gives it back.
  - Wayland sessions use the RemoteDesktop portal's EIS (libei, `reis` crate). The user is asked once; the restore token is kept in the data folder.
  - A character outside the compositor's keymap goes through the paste route of ADR-0073.
- **Layouts (`LayoutSource`):** the keymap through xkbcommon, from X11's XKB state or the EIS keyboard's keymap. The list and the pick go through KDE's `org.kde.keyboard` or GNOME's input-sources settings.
- **Other UI ports:**
  - `Screens` and `SystemLook` come from Qt and the XDG settings portal (colour scheme, accent, contrast).
  - `Tray` is a StatusNotifierItem; `Instance` a lock plus a Unix socket in the runtime folder; `Memory` reads `/proc/self`.
  - `KeyGuard` uses the Secret Service; `Backdrop` draws none.
- **Only tested features ship:** an adapter table `kx-platform-linux/ships.toml` lists the modules this platform offers.
  - `picked` leaves out the others, and their keys hide, as a build without the scroll module already does.
  - A module joins the table only after its hands-on check.
- **One boot for both systems:** `run.rs` composes over one platform type per system (`OsPlatform`). The uiAccess, DLL pin and GPU pick stay behind `cfg(windows)`.
- **Crates:** x11rb, xkbcommon, zbus, ashpd, reis, oo7, atspi, each through `kx-licence-check` first. HTTPS stays in the worker (invariant 4).
- **Budgets:** kx-gates gains `g8 linux`: start time, idle private memory (`smaps_rollup`) and idle CPU (`/proc` stat), within ADR-0070's limits.
- **macOS:** a CI `macos` job on `macos-26` builds and tests every crate it can, `kx-ui` with Qt included; the window half of G15 waits for a real Mac.
  - `kx-platform-macos` follows the fit report: a non-activating panel above the menu bar on all Spaces, `CGEventPost` typing, `UCKeyTranslate` layouts, the menu-bar icon, a Unix-socket instance, Keychain, `NSWorkspace` session notices.
  - Its `ships.toml` lists only what GitHub's Macs can test; the rest answer through the shared absent adapters.
- **ADRs:** 0074 Linux windows go through X11; 0075 Wayland typing through the portal's EIS; 0076 each platform ships only hand-tested modules; 0077 Settings fits the work area.

## Tasks
1. **Settings size fits the work area.** Files: `kx-ui` hub Settings place, `bridges/settings.rs`, `SettingsWindow.qml`, `tokens/settings.toml`.
   - Test first: a 960×492 work area gets an 880×476 window inside it, and a 600×380 one gets `least_px` at its start.
   - Implement: `place` returns the size with the place; QML takes both. Verify: `cargo test -p kx-ui settings` passes.
2. **Pages hold the rows that fit.** Files: `SetPage.qml`, the hub's Settings view, `bridges/settings.rs`.
   - Test first: the hub pages 12 rows 3 to a page after `fit(3)`. A Quick test `tst_settings_fit` at 960×492 keeps the footer inside and every slot at `slot_least_px` or more.
   - Implement: the page sends `fit` when its room changes. Verify: the Quick tests in one process, all pass.
3. **Settings hands-on at 200 % on this PC**, then 125 % again; footer, pager, Save order and Add are on screen.
4. **Linux builds with Qt.** Files: `.github/workflows/ci.yml`, `.github/actions/qt`, `crates/kx-ui/qmltest`.
   - Test first: the Linux package lists move `keyxtend`, `kx-ui` (with Qt) and `kx-test-icons` into the Qt build.
   - Implement: Qt 6.11.2 on Linux; Quick tests offscreen; `tst_fit` gated on the font engine (P15 note). Verify: in WSL, clippy and tests for those packages pass.
5. **`kx-platform-linux` skeleton** (`kx-new-module`): `LinuxPlatform` with every provider, `ships.toml` and `OsPlatform` in the app.
   - Test first: `ships.toml` refuses an unknown module; a boot on the fake platform without the mouse module shows no mouse key.
   - Verify: WSL `cargo test -p kx-platform-linux -p keyxtend` passes; `cargo xtask tidy` passes.
6. **Session and window route.** Test first: `Session` from env tables (X11, Wayland, GNOME, KDE, none). Implement the guard over x11rb. Verify: unit tests pass; live in G16.
7. **Typing on X11.** Test first: the press plan for a character outside an EN, FR or AR keymap borrows one keycode and gives it back. Implement over XTest.
8. **Typing on Wayland.** Test first: the restore token round trip, the press plan over an EIS keymap, and a character outside it taking the paste route. Implement over ashpd and reis.
9. **Layouts.** Test first: xkbcommon labels for `us`, `fr` and `ara` match the golden tables' shared keys. Implement the list and the pick for KDE and GNOME.
10. **UI ports:** screens, look, tray, instance, memory, key guard, folders. Test first: each port's pure part (portal values, socket messages, `/proc` parse, XDG folders).
11. **Linux stage:** `cargo xtask stage` on Linux puts the program, the worker, Qt's libraries, the `xcb` plugin and the QML modules in one folder. Test: `ldd` finds every library on Ubuntu 24.04.
12. **Virtual PCs:** VirtualBox with Ubuntu 26.04 (GNOME 50, then KDE Plasma 6.6 added) and Ubuntu 24.04 (GNOME 46), installed unattended, signed in automatically, reached by SSH with a key made for them.
13. **G16 core,** in GNOME 50 Wayland, KDE 6.6 Wayland and X11, and GNOME 46 X11 and Wayland: on top, no focus, typing EN/FR/AR into the text editor and Firefox, 100 % and 200 %.
14. **Features one by one,** each with its port, tests and hands-on check, then into `ships.toml`:
    - shortcuts and power; the scroll pad; clipboard history; prediction's box watch and the selection chips (AT-SPI);
    - the worker on Linux, then Quick-fill's backup and pictures; voice here (microphone, CPU engine) and in the cloud;
    - Snip (portal); mouse hold (X11 only); lock and sleep (logind); reveal and links (portals).
    - the key file that stands in for a missing or locked key store (ADR-0097, owner 2026-12-18).
14a. **KDE's clipboard on Wayland (ADR-0098, owner 2026-12-18).** Files: `clip/wl.rs` and its parts in `kx-platform-linux`, `clip.toml`, the app's Linux `Os`.
    - Test first: mime names numbered as the shared format rules want; a pipe read stops at the cap, at the sender's end and at its wait; a copy's note is ours, marked or read, as on X11.
    - Implement: a watch and a writer over `ext-data-control-v1`, each on its own connection and thread, picked when the compositor offers it; GNOME keeps X11's route.
    - Verify: unit tests in WSL; in the KDE test PC a copy from a Wayland app reaches the history, and an insert pastes into it.
14b. **Selection chips on Linux (ADR-0099, owner 2026-12-18).** Files: `selection.rs` and its parts in `kx-platform-linux`, `a11y.toml` and the a11y parts, `SelSpot` and `StripSpot` in `kx-module-api`, the strip in `kx-mod-selection`, `hub/sel` in `kx-ui`, `ships.toml`.
    - Test first: kinds from roles and states; first and last lines from three boxes; a Wayland box trusted only when it differs from its window box; a stand-in app's selection read up to its cap, its password box never read; an unplaced selection draws a strip by the keyboard, on Linux alone.
    - Implement: the watch over AT-SPI with the shared run; the `unplaced` flag through the module to the hub, which places that strip by the first box QML lists (the keyboard, else the bubble).
    - Verify: unit and bus tests in WSL; in the test PCs Copy, Cut, Paste and Translate act in GNOME Text Editor, KWrite and Firefox, beside the text on X11 and by the keyboard on Wayland.
14c. **The mouse module on Linux (ADR-0100, owner 2026-12-18).** Files: `pointer.rs` and its parts in `kx-platform-linux`, `pointer.toml`, the app's Linux `Os`, `ships.toml`, the mouse key's setup note.
    - Test first: a frame of kernel events read into the hook's events; positions summed from moves, or scaled from a tablet's axes; acts written as kernel events; our own copy of a device never read; a missing rule told as a setup step; an engine that panics lets go once and then lets everything pass.
    - Implement: the hook grabs each mouse through the kernel and speaks through a copy of it made with `uinput`, on X11 and Wayland alike; a one-time system rule, set up with the system's own password prompt, lets the signed-in user do so. A guard gives every mouse back when the hook stalls.
    - Verify: unit tests in WSL; in the test PCs hold-to-right-click and Grab act in GNOME and KDE, on Wayland and X11.
14d. **Voice on Linux (ADR-0101, ADR-0102, owner 2026-12-18).** Files: `stage/engine.rs` and the stage tables, the worker's `build/engine.rs`, `voice.rs` and `away.rs` with their parts in `kx-platform-linux`, `tls.rs` and `wire.rs` in `kx-platform-net`.
    - Test first: each system's engine table validated and placed beside its worker; cores and memory from stand-in kernel files; a lock flag and a sleep signal from a stand-in logind; heads, chunks and ends of an HTTP answer, whole and a byte at a time; an untrusted server gets no byte of a request.
    - Implement: the engine's processor parts beside the worker, the microphone through ALSA, the models disk, the away watch, and HTTPS through rustls for Linux and macOS.
    - Verify: unit and bus tests in WSL; in the KDE test PC the Download button fetches Whisper Small, and the check clips in English, French and Arabic, played into a virtual microphone, type their text.
15. **Budgets:** `g8 linux` in each virtual PC; readings recorded in the test report.
16. **macOS job:** build and test on `macos-26`; pushed only with the owner's yes.
17. **macOS fit report:** each feature's macOS way, permission, limits and verdict, voice models included.
17a. **macOS adapter:** test first each port's pure part (key-code tables, flag sets, socket messages); implement over objc2 and Core Graphics. Verify: the `macos` job builds, lints and tests it.
17b. **System key drawings (ADR-0078):** test first that each host's bottom row picks its drawing or word; add `penguin.svg` and the `cmd` word.
18. **Records:** the ADRs, `platforms.md`, `docs/security/kx-platform-linux.md`, the README's Linux part, CHANGELOG, WORKLOG and FEATURES.
19. **Review and finish:** `kx-review`, `kx-security-check`, `kx-module-done`, one pull request after the owner's yes.

## Edge cases
1. A work area under `least_px`: the window takes `least_px` at the work area's start.
2. The scale changes while Settings shows: size and rows fit again.
3. A page with notes or theme cards in fewer slots keeps every row whole.
4. Arabic: the fitted window mirrors as before.
5. No session type in the environment: X11 when `DISPLAY` is set, else a plain log line and the end.
6. A Wayland session without XWayland: a plain note, and the app ends.
7. The portal refused or dismissed: typing waits with a notice and asks again at the next start; a stale token asks once more.
8. A character outside the keymap, on X11 and on Wayland.
9. The layout changes while a key is held.
10. A second copy: `--show` and `--quit` through the socket; a stale socket after a crash.
11. No Secret Service, or a locked one: the key file stands in (ADR-0097); a store sealed under the keyring waits for it, with a notice.
12. No tray host (GNOME without AppIndicator): the gear key still opens Settings.
13. Screens of mixed scale through XWayland.
14. `ships.toml` names an unknown module: its test fails.
15. KDE on Wayland: a copy too large, one marked by a password manager, one of ours, and a clear, each told as on X11.
16. An app that never sends what it offered, or never reads what we offer: each side gives up after `reply_ms`.
17. Voice: the session locks or the PC sleeps while dictating; the dictation stops and its sound is wiped.
18. Voice: no microphone, or one taken away; the bar says so.
19. A download whose server is not trusted, stalls, ends early or answers no HTTP: each a plain fault, and the part is kept.
17. The compositor goes away: the watch ends with a log line; the next write connects again.
18. Chips: a password box, marks in a box of one line, a terminal, an app that tells half, a box with no height, a Wayland box equal to its window box, a selection heard in another app after a focus, a KDE app that sends no selection event but moves its caret, a box that holds the focus again after GNOME's shell took it, an Arabic selection on many lines, no keyboard or bubble shown.
19. Mouse: a device plugged in or out while the hook runs, our own copy seen as a new device, a tablet's axes, a missing rule or `uinput`, the hook stopped while a button is carried, a hook that stalls, a move right after a press the hook makes, a stop inside that gap, a press inside it, two presses at once, a touchpad-only PC, events the kernel dropped.

## Security
- Capabilities stay as on Windows; the injector serves `InjectInput` only.
- The socket sits in the runtime folder (mode 0700) and checks the peer's user id; the restore token's file is mode 0600.
- X11 lets any client read keys; the security note says so, and logs never hold typed text.
- `docs/security/kx-platform-linux.md` lists the threats, data classes and IPC inputs.

## Manual checks
- Windows: Settings at 200 % and 125 % (task 3).
- Linux: G16 in each session (task 13), then each feature's own check (task 14), by the owner in the virtual PCs.

## Done when
- The [Definition of Done](../../roadmap.md) holds, G16 passes in all five sessions, and the budgets are recorded.
- CI's Linux job builds the app with Qt, the macOS job builds and tests `kx-platform-macos` and the app, and the fit report is written.
