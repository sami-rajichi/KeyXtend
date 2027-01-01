# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

- On Linux, a mended D-Bus library: another program's message can no longer cut KeyXtend off from the system or use up its memory (RUSTSEC-2026-0724, -0740, -0751 and -0752).
- A [privacy policy](PRIVACY.md) says on one page what KeyXtend keeps, for how long, what can leave your computer, and how to delete it.

## [1.0.0] - 2026-12-25

The first version for everyone: a keyboard and a mouse in one, on your screen, all with one click. It is free, for Windows 11 and Linux.

- **Keyboard:** it writes English, French and Arabic into the program you use, finishes your words, and has the usual shortcuts as keys. Three looks, each light and dark.
- **Mouse:** hold the button still to right-click, let Grab drag and select with clicks alone, and scroll with the arrows of the scroll pad.
- **Voice typing:** your speech becomes text on your own PC. A cloud service writes it only if you switch one on, with your own key.
- **What you copied and what you write often:** a history of texts, pictures and files, and Quick-fill for logins, addresses and more. Both are stored encrypted and open with your own account; whoever uses your signed-in PC can use them too.
- **Selected text:** small keys beside it copy, cut, paste or translate.
- **Snip:** pictures of the screen, with a small editor to draw on them, and videos on Windows.
- **Settings:** every part has its page, all with clicks.
- **Getting it:** an installer and a portable folder for Windows, a package for Ubuntu and Debian, and one command for most other Linux systems since 2022, with an Intel or AMD processor.
- **Not yet:** no videos on Linux, no pictures of the screen on GNOME with Wayland, and no version for the Mac. [What is different on each system](docs/systems.md) tells more.

### Everything, phase by phase

The list kept while KeyXtend was built, for the curious. P1 to P15 are its phases, and each ADR is a decision with its reasons ([all of them](docs/adr/README.md)).

#### Added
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
- The Settings window (P13): opened by the side block's Settings key or the tray, in the keyboard's language and theme, with a section per part, five rows a page, steppers, switches and choices, and each change applied after a short pause; the focus goes back to the last app at close (ADR-0063, ADR-0064).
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
- Linux (P15): the keyboard on X11 and Wayland, with GNOME and KDE, and every feature but video recording: mouse assist, the scroll pad, shortcuts and the Power key, word suggestions, clipboard history, Quick-fill, the selection strip, voice typing, Snip's pictures and the sounds (ADR-0074 to ADR-0106). On GNOME with Wayland, Snip does not work.
- macOS (P15), not released: typing, shortcuts, the scroll pad, the Power key, clipboard history, word suggestions and Quick-fill, built and checked on GitHub's Macs until a check by hand.
- A page that tells what is different on each system, `docs/systems.md` (P15).
- A banner that says saved data stayed locked, with Try again, and one that says why a suggestion was not typed (P15).
- The keyboard starts when you sign in, and the first switch of Features and system turns that off; an off made in the system's own startup page stays (P14, ADR-0110).
- New versions (P14): KeyXtend asks once if it may look; after a yes it reads one small file a week, or sooner if the last try failed, from its page on GitHub and tells you when a newer version is out, with a button that opens the download page. It downloads nothing. Settings has a switch and Look now, on the About page (ADR-0111).
- The app's own icon, a grey K keycap behind a blue X (P14): on the program, its shortcut and Task Manager, in the tray, on the minimise bubble and the banners. On Windows both programs tell their name, version and maker.
- Settings stands in the taskbar as a small program of its own, with its name, the icon with a gear, and a pin that opens it again; `keyxtend --settings` does the same (P14).
- Settings, Look, Advanced has a switch to draw without the graphics card, for a slow computer or a faulty card. Soft shadows go, and it applies at the next start (P14).
- On KDE, after a change of the display's scale, a banner says that KeyXtend takes the new one only when it starts, with a Quit button (P14).
- The notice of every part made by others, in a `licenses` folder beside the program, and Microsoft's Visual C++ runtime beside it on Windows, so no PC needs that installed first (P14).
- An About page in Settings, the last row of Features and system (P14): the version, the maker, the website, where to report a problem, the licence in one sentence, and the parts by others with their licences.
- On Windows, a copy that runs the simple way says at each start that it stays below the Start menu and cannot type into apps run as administrator, and how to add the full powers: run the installer again, or install the portable copy. Don't show again ends it, as does a switch in Features and system, Advanced (P14).
- A Windows installer and a portable folder (P14, ADR-0116): `KeyXtend-Setup-<version>.exe` in English, French and Arabic installs for the whole PC, asks about full powers with nothing ticked, starts KeyXtend at sign-in, updates over an older version and removes everything it added; removal asks whether to keep your data, and keeps it unless you say otherwise. The portable zip runs from any folder and keeps its settings beside it. Both carry the user agreement.
- A package for Ubuntu and Debian, which Linux Mint should take too, though it was not tried (P14, ADR-0112): `KeyXtend-<version>-amd64.deb` installs like any other program, brings the libraries and the mouse rights KeyXtend needs, so it asks for no password later, and starts KeyXtend when anyone signs in. An update leaves a running keyboard running, and a removal takes everything but your data.
- One terminal command for most Linux systems since 2022, with glibc 2.35 or later and an Intel or AMD processor (P14, ADR-0112), checked by a program on Ubuntu 22.04, Debian 12 and 13, Fedora 43 and Arch: it installs the package on Ubuntu and Debian, and goes into your own folder without a password elsewhere. The same command updates KeyXtend while a running copy goes on, `--remove` takes it away and keeps your data, and each step is said in English, French or Arabic.
- The files for a listing in winget, which comes soon after 1.0 (P14, ADR-0109): `cargo xtask dist winget` makes them from the built installer, with its version, release address and fingerprint, and the texts in English, French and Arabic. An install by winget will go the simple way, with the full powers for whoever asks for them.
- Every file of a release is built by GitHub from its version tag (P14, ADR-0120) and comes with `SHA256SUMS`, a signed proof of origin that `gh attestation verify` checks, and a list of every part inside the packages of each system.

#### Changed
- KeyXtend for Linux is built on Ubuntu 22.04, so it also starts on Ubuntu 22.04 and Debian 12, not only on Ubuntu 24.04 and later; it should also start on Linux Mint 21, which was not tried (P14, ADR-0112).
- One Windows program for every way to install it: it asks for no uiAccess, which an install turns on in a copy that it signs and checks before it takes the program's place (P14, ADR-0108).
- Settings fits small screens and leaves out rows that do nothing on a system (P15, ADR-0105).
- The theme is chosen in Settings; the top bar's palette button is gone (P13).
- Settings shows the mock-up's own icons for Advanced, five sections and their features, the panel buttons and a feature's status, and a starting feature's loader turns (P13).
- Windows are made on first use: Settings at its first open, the banner, selection strip and dictation bar at their first show, all kept after, and Snip's at each snip, freed after (ADR-0068).
- Settings' text, the Look page's previews and the clipboard titles draw by distance field with grey edges, which costs far less memory (ADR-0069).
- Version 1's budgets: a start within 800 ms, idle memory within 130 / 170 MB and idle CPU within 0.5 %, with the old figures kept as goals (ADR-0070).
- A malformed section version in the settings file repairs each value alone instead of resetting the section (P13).
- The licence: KeyXtend is now view only, all rights reserved, and the app is free under its own user agreement (ADR-0030, ADR-0121). Versions published before keep the GPL-3.0-or-later.
- `[ui] frame_latency` defaults to 0, so a window shown again draws at once (ADR-0061).
- The voice engine is transcribe-cpp 0.6.0, and Cohere Transcribe 2.0 Nano is the default model in every language it knows but French, which keeps Parakeet (P13.5).

#### Removed
- The Slint and Tauri prototype keyboards from the toolkit test round.
- The toolkit test round's mirrored Arabic panel; G7 now types Arabic in the Settings window (P13).
- Lemonfox and the hidden OpenAI, Mistral, Together and DeepInfra voice services (P13.5, ADR-0072).
- Gate G26 (German, Russian, Hebrew and Persian) from CI, as the app is tested in English, French and Arabic only (P13.5).

#### Fixed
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
- The keyboard and its bubble move out of the way when the taskbar grows, on every system (P14).
- With Windows set to keep a language per app, shortcuts and key presses sent to Settings use Settings' own layout, not the last app's (P14).
- Word suggestions no longer fall back to the default words after each letter while a program with no window, such as a browser run by a tool, keeps saying it took the focus; when a busy system is late to name the box, they come back by themselves (P14).
- When the system is asked which box has the focus and gives no answer, a dictated text is typed but not kept in History, and no speech goes to a cloud service, as the box may hold a password; the local model writes it, or the bar says why when none is ready (P14).
- The keys' sounds come back with the next press after headphones are plugged in or out; before, keys could stay silent until a short pause (P14).
- Try again starts a feature that stopped while it ran, such as the clipboard history; before, its banner's button did nothing (P14).
- On Linux the log says once a run what the system cannot do, as "not on this system", instead of eight warnings at every snip (P14).
- Mouse assist says when it found no mouse, as with a touchpad alone on Linux, instead of that the system refused it; a mouse that another program holds is still told as refused (P14).
- Six settings of the clipboard history, Quick-fill, snips and scrolling have names or hints that say what they do, and SECURITY.md lists everything that can leave the PC (P14).
- The card a cloud voice service is switched on with says when your voice is sent: when a dictation ends, also by itself, and never while you speak (P14).
- Linux no longer shows "Follow an app's clear", which did nothing there (P14).
- Open my settings folder said nothing when the folder did not open; its row now says so (P14, ADR-0114).
- On Linux a button's name no longer stays on the screen after the pointer went to another window (P14).
- A keyboard that hangs no longer keeps a new one from starting: start KeyXtend again, and after about ten seconds with no answer the new one ends the old and takes its place. `keyxtend --quit` ends a hanging one too (P14, ADR-0118).
- GNOME on Wayland asks for its typing permission once, no longer again at the next sign-in (P14).
- The desktop's list of start-up programs shows KeyXtend with its icon and what it is (P14).
- A dictated text that was not typed in full, and that History does not keep, stays on the bar until you close it or dictate again, also after Undo insert or a Try again that fails; before, it went after nine seconds. No text goes while it is still being typed (P14).
- When KeyXtend cannot start, Windows says so and tells where its own on-screen keyboard is; before, a click on the icon did nothing (P14, ADR-0122).
- Settings lists Mouse assist, the scroll pad and Power with Try again when one of them stopped, as it does the other features (P14).
- The Windows installer never starts KeyXtend as administrator, also when it was opened with "Run as administrator" itself, and it refuses another folder named on its command line (P14).
- The one command for Linux goes on by itself when its download is cut, and asks for the password before the download, not after it (P14).

#### Security
- Every Windows release build loads its libraries, plugins and QML only from its own folder and the system's, and Qt keeps no compiled QML in a user's folder (P14, ADR-0108).
- On Windows a crash of KeyXtend or its helper sends no report on its own, as one could hold text you typed, and no shipped file names the PC that built it (P14).
- On Linux the file that a system may keep of a crash holds almost nothing of KeyXtend's memory, only the few bytes that the processor held at that moment (P14).
- serde_json moves to 1.0.157 for RUSTSEC-2026-0649, 0650 and 0659, and the yanked serde 1.0.229 and pin-project-lite 0.2.17 move to 1.0.230 and 0.2.19 (P13).
