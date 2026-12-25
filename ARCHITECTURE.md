# Architecture

This file is a short map for anyone working on the code, human or agent. For *what* we build, read `docs/superpowers/specs/2026-09-26-accessible-keyboard-design.md`. For *why* a decision was made, read `docs/adr/`. This file only says *where things are* and *which rules must never be broken*.

## Bird's-eye view

```
┌──────────────────────────── keyxtend.exe (uiAccess, signed, Program Files) ───────────────────────┐
│  Qt Quick UI in QML (keyboard, panels, overlays, settings)                                         │
│        ▲ cxx-qt bridge objects (QML ⇄ Rust)                                                        │
│  ┌─────┴──────────────────────────── kx-kernel ───────────────────────────────┐                   │
│  │ module registry · lifecycle · typed event bus · service registry ·           │                   │
│  │ capability grants · settings + migrations · health monitor · tracing         │                   │
│  └─────┬───────────────┬───────────────┬───────────────┬──────────────┬────────┘                   │
│   kx-mod-keyboard  kx-mod-mouse  kx-mod-scroll  kx-mod-predict  kx-mod-clipboard …            │
│        │ (ports only: traits from kx-module-api)                                                  │
│  kx-platform-windows  (SendInput, hooks, UIA, clipboard, DPAPI, window styles)                    │
└────────┬───────────────────────────────────────────────────────────────────────────────────────────┘
         │ inherited anonymous pipes, versioned frames (kx-ipc)
┌────────┴─────────── keyxtend-worker.exe (normal rights, one process per job) ────────────┐
│  voice (mic, transcribe.cpp, no network) · fetch (model downloads over HTTPS) ·          │
│  speech-net (cloud speech over HTTPS, no mic) · media thumbnails and snip PNGs ·         │
│  record (screen video and sound, no network) · pick (Save and folder dialogs) ·          │
│  vault (backup boxes, KeePass files) · news (which version is the newest)                │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

**Why the keyboard itself is the uiAccess process:** Windows puts a window in the always-on-top band above the Start menu only if the process that owns the window has uiAccess (ADR-0003). Every release build is the same protected program without uiAccess, which an install turns on in a copy, signed and checked before it takes the program's place (ADR-0108). uiAccess processes can also bypass UIPI, so the uiAccess process is kept **small and trusted**:

- it has no network access;
- it never parses untrusted images, files or audio.

All of that goes to workers (ADR-0004).

## Code map (Cargo workspace, flat `crates/`, folder name = crate name)

```
Cargo.toml               virtual workspace; every crate carries its one version
rust-toolchain.toml      pinned stable toolchain
deny.toml                cargo-deny: licences, advisories, bans, sources
apps/
  keyxtend/              composition root: picks the system's adapter through the `os::Os` trait, where each
                         `os/<system>.rs` names every provider (the absent port where a system has none yet), and the
                         enabled modules the adapter's `ships.toml` offers (one Cargo feature per module; P15), less
                         the settings rows it hides (ADR-0105); the command line, one running copy (it ends on Quit,
                         ADR-0067, and a new start ends one that hangs, ADR-0118), the log, the panic hook and Qt's
                         hardened start; the system's own message when the windows never came up (`nostart.rs`,
                         ADR-0122); the data folder, owner-only on Unix (`kx_platform::owned`);
                         the packs' folders and the sealed store's folder (`words.rs`, P7); the clipboard history's
                         folder, made at boot (`clip.rs`, P8); the notebook's folder (`vault.rs`, P9); the probe before
                         the log and the settings, and a hidden run's memory stores and banner, with the questions
                         about copies left behind (`hidden.rs`, ADR-0037); voice typing's folders (`voice.rs`, P11);
                         every Windows release build pins where libraries, plugins and QML load from (`PINNED`, ADR-0108);
                         a copy without the full powers its system could give (`Os::powers`, Windows' uiAccess) shows the
                         simple way's note once a start, in a build people get (`simple.rs`, `SHIPPED`; P14);
                         `gate-input` makes the gate-only test build (`--sim-input`, `--scale` and its flags, unpinned,
                         refused by the stage and `dev-install`; ADR-0027), `gate-voice` a voice one (`played.rs`)
  keyxtend-worker/       worker binary over its stdin and stdout: the `media` job decodes PNG and DIB images into small
                         RGBA pixels, and makes the `CF_DIB` an inserted PNG goes with (P8, ADR-0034); the `vault` job
                         makes padlocks, seals, opens and checks backup boxes and reads KeePass files, with `age` and
                         `keepass` (P9, ADR-0038); the `voice`, `fetch` and `speech-net` jobs (P11); the `record`
                         and `pick` jobs and the media job's `Encode` (P12, ADR-0056); the
                         `news` job, which reads the newest version's number from one address (P14, ADR-0111)
  keyxtend-setup/        the installer's helper, Windows only (P14, ADR-0115): run as an administrator with one switch,
                         `--sign` gives the keyboard beside it uiAccess with a key kept in memory and a certificate the PC
                         trusts, `--remove` takes them back; the rules and calls are kx-platform-windows' `sign`
crates/
  kx-module-api/        Module trait, Manifest, Capability, ports (service traits, the pointer hook's too: ADR-0027,
                         the scroll target's: ADR-0029, `Shortcuts`, gated by `InjectInput`, and `PowerDialog`, by
                         `Capability::Power`: ADR-0031; the box watch, packs, sealed store and word events: ADR-0033;
                         `Clipboard`, `ClipboardWriter`, `SealedShelf`, `Pictures` and the clipboard panel's events:
                         ADR-0034, `ClipPanel` gated by `ReadClipboard`: ADR-0035; `Calendar` and `probe_ok`, the one
                         rule that only an absolute path in the system's own style is looked at (`PathRoot`, ADR-0062),
                         any other being `FileFact::Unchecked`: P8;
                         `Boxes`, `Places`, `Random` and Quick-fill's events and pages: ADR-0038, ADR-0039;
                         `SelectionWatch`, `WebLink`, the chips' events and the strip's place, `geom::anchor`:
                         ADR-0041; the voice ports, events and views: P11, `SpeechKey` gated by `Capability::Speech`
                         and Snip's `MicPassKey` by `Microphone`: ADR-0058), events, Clock and Mono,
                         settings contract, with its page model, `SettingsSpec.offers` and `SettingsDesk` gated by
                         `EditSettings` (P13, ADR-0063), `HostOs` (ADR-0065), `ChipRoom` and `NoticeAsk.picks` (P13),
                         notices, Redacted<T> and `Secret`, and `text`: folding and casing, which
                         prediction and the clipboard search share (P8), and Quick-fill's search too; it re-exports the
                         worker's memory figures and the box facts from `kx-ipc` (`READ_TIMES`, `DECODE_BYTES`), so the
                         settings checks follow the worker (P8, ADR-0036)
  kx-kernel/            registry, lifecycle state machine, event bus, service registry,
                         grants, boot and runtime controls, the Settings desk, redacted log
  kx-settings/          versioned TOML settings, repair, migrations (never edit an old migration)
  kx-ipc/               worker frames (P8): asks, replies and their codec, each field and length checked before a
                         buffer grows; no auth, as the pipe is anonymous and only the started worker inherits its ends;
                         the vault job's frames, with secrets in wiped buffers, and the box's facts and caps (P9); the
                         voice, fetch and net frames, the `[voice]` ranges and the gate's names (P11); the news
                         frames and `AppVersion`, the three-number version (P14)
  kx-platform/          Platform (clock, AppDirs and the data folder rule, `VAULT_DIR`) and the UI ports (WindowGuard,
                         with the entry watch and `lay_under` from P5, `lay_low` and spared titles from P12, and the
                         last front window that is not ours from P13: ADR-0064; EscWatch, the Esc presses we did not
                         send while frozen screens show: ADR-0059; Screens, SystemLook, Backdrop, Instance, Tray:
                         ADR-0019, TaskButton, Settings' own button in the taskbar: P14, Memory: ADR-0023, Speaker: P4,
                         `Reveal`, which shows a folder in the file manager: P8, `Hidden`, the hidden-run probe and its
                         copies: ADR-0037, `OpenApps`, the apps open now: P13, and `SignIn`, the start at sign-in:
                         ADR-0110); the OS-neutral halves that every adapter shares: `packs` (folder order, file name,
                         size, over an adapter's `PackDisk`)
                         and `field` (the watch's run, its `kx-field` thread and read deadline, a dead watch, our own
                         focus keeping the last box, the kind order, over an adapter's `Probe` and `Reader`; P7),
                         `worker` (P8: the one worker host, which starts a job on demand, one ask at a time within a
                         deadline, checked replies, a backoff and an idle stop, over an adapter's `Spawner`),
                         `pictures` (its `kx-pictures` session thread and media frames), `boxes` (P9: its `kx-boxes`
                         session thread and vault frames) and `mirror` (P9: the probe's steps, the copies list and the
                         checked delete, over an adapter's `MirrorDisk`), and `selection` (P10: the watch's `kx-select`
                         thread, its settle wait, look cap and read deadline, over a `SelProbe`); and the voice hosts
                         (`worker/stream`, `speech`, `models` and `cloud`; P11); `speaker` (the speaker's thread, voice pool and idle
                         stop, over an adapter's `Os`: ADR-0103); and, for every adapter (P15),
                         `SteadyClock`, `HomeTable` (the per-user folder a Unix adapter's `dirs.toml` names; Windows
                         has none) with `DirsError` keeping each cause, `PlainPlatform` (a clock and those folders),
                         `owned` (Unix owner-only folders, the mode from `owned.toml`), `ships` (the modules a system
                         offers, each id checked, the core required), `absent` (each port's "not on this system"
                         answer), `clip` (which of a copy's formats are read, its marks, caps and notes), `places` (the
                         backup folders' rules), `snip` (the freeze, the dialogs' checked answers) and `ui::Command`'s
                         words and command-line flags
  kx-platform-windows/  the only crate that may call Win32/WinRT: input, hooks, UIA, windows, look, tray, sound, the
                         scroll target (`scroll`), the shortcuts (`WinShortcuts`, from the `shortcuts.toml` and
                         `keynames.toml` tables), the power dialog (`WinPower`), the box watch (`WinFieldWatch`, kinds
                         from `field.toml`), the packs' maps (`WinWordPacks`) and the DPAPI key guard (`WinKeyGuard`,
                         P7); the worker's start (`WinSpawner`: a restricted token with no admin group or privilege but
                         change-notify, uiAccess cleared, Medium integrity, all read back before it runs, only its
                         pipes inherited, in a job; P8), the clipboard watch and writer (`WinClipboard`,
                         `WinClipboardWriter`, formats and markers from `clip.toml`; its file facts follow no link),
                         the local time (`WinCalendar`), the drive's free space (`WinDiskRoom`) and the reveal through
                         the running Explorer (`WinReveal`, P8); the backup's places (`WinPlaces`, from `places.toml`:
                         cloud folders by environment, label and parts, removable drives, the folder list, writes in
                         one step) and the hidden-run probe (`WinHidden`, from `redirect.toml`; P9); the selection
                         watch (`WinSelectionWatch`, kinds from `selection.toml`) and the web link (`WinWebLink`,
                         through Explorer's desktop shell as the reveal, `explorer.rs`), with every UIA handler locked
                         (P10); the worker's kept variables and own folder (`worker/env.toml`) and the voice adapters
                         (`voice`, `WinSessionWatch`, `WinFolderReveal`; P11); the frozen screens' order
                         (`window::top::lay_low`) and the Esc watch (`WinEscWatch`, `esc`; P12, ADR-0059); the last
                         front window, noted by the tray's front-window hook and the layout reader, and the open apps
                         with their windows' icons (`WinApps`; P13, ADR-0064); a hanging copy's end, aimed by the pure
                         `instance::aim` (ADR-0067, ADR-0118); Settings' taskbar button (`WinTaskButton`), crash
                         reports without our memory (`crash`) and the message box of a start that cannot come up
                         (`WinAlert`, ADR-0122; P14); the setup helper's run (`sign`, its table `sign.toml`, its
                         rules over a `Pc` and Windows' own `sign::win::Machine`; ADR-0115)
  kx-platform-macos/    macOS adapter (P15) over the `objc2` bindings: clock, Application Support folder, `ships.toml`
                         with the core modules; typing and shortcuts posted with Core Graphics over each input source's
                         characters (TIS, `UCKeyTranslate`), our panels in the assistive-tools level, screens in points
                         (the core's pixels there), the menu-bar icon, look, links and Finder; AppKit and TIS are asked
                         on the main thread (`mainloop`); the focused box through `ax` (ADR-0088), the login keychain's
                         wrap key (ADR-0087), the clipboard by its change count (ADR-0090), the scroll pad, the power
                         dialog and the backup places; key codes, keymaps and plans are pure and tested everywhere
  kx-platform-linux/    Linux adapter (P15): clock, XDG data home, `ships.toml` with the core modules; the session
                         and Qt's `xcb` pin, the X11 window guard and screens (ADR-0074), our no-focus windows unmanaged
                         (ADR-0080); typing, shortcuts and layouts over one xkbcommon keymap, sent by XTest on X11
                         or the portal's EIS on Wayland, whose link comes back at the next key (ADR-0075, ADR-0093);
                         the tray (StatusNotifierItem), look, links and folders over D-Bus portals; the key guard
                         (Secret Service), memory, disk room; the clipboard on X11's selection (ADR-0084), the focused
                         box over AT-SPI (ADR-0086), the scroll trip (ADR-0083) and Snip by the X server or the
                         Screenshot portal (ADR-0089); one order of our windows (`x11/{place,floor}`, ADR-0092);
                         voice typing's hosts (`voice`, ADR-0101), logind's lock and sleep (`away`) and the sounds over the sound
                         service's protocol (`sound`, ADR-0103)
  kx-platform-unix/     what the Linux and macOS adapters share (P15): one running copy on a lock file and a Unix
                         socket, owner-only folders opened without links, the local calendar, the mapped word packs
                         and the worker's start (ADR-0085), the data keys' guard (`keyguard`) and the scroll run
  kx-platform-fake/     deterministic fake for tests (records injected input, fake clock, golden layout tables, a
                         layouts service, the UI ports and the speaker); `FakePointerHook` runs an engine on the test's
                         thread, and its `let_go` and `give_up` act as the real host does; `FakeScrollTarget` answers
                         scripted aims and reaches and records turns; `FakeShortcuts` lists scripted shortcuts and
                         records sends with their held keys, `FakePowerDialog` counts opens or fails on cue, and the
                         fake layout source's `types_any` follows a held Ctrl as Windows does (P6); `FakeFieldWatch`,
                         `FakeWordPacks` and `FakeSealedStore` script boxes, packs and blobs (P7); `FakeClipboard`,
                         `FakeClipboardWriter`, `FakeShelf`, `FakePictures`, `FakeCalendar` and `FakeReveal` script
                         copies and files, record writes, keep folders of blobs, queue draws, set the wall time and
                         record folders shown (P8); `FakeBoxes`, `FakePlaces`, `FakeHidden` and `FakeRandom` script
                         boxes, places, hidden runs and random bytes (P9); `FakeSelectionWatch` and `FakeWebLink`
                         script spots and reads and record links (P10); the voice fakes (P11); kx-module-api's
                         contract test uses it too
  kx-platform-net/      worker-only HTTPS (WinHTTP on Windows, rustls on Linux and macOS, ADR-0102): the `fetch` job's
                         downloads, the `speech-net` job's POSTs, which follow no redirect, and the `news` job's look
                         (P14); `keyxtend` must never depend on it (P11)
  kx-platform-record/   worker-only screen recording, re-timed copies and the system's file dialogs (the `record` and
                         `pick` jobs, `record.toml`), and the Windows adapter's `crash` file for the worker (P14); `keyxtend`
                         must never depend on it (P12, ADR-0056)
  kx-ui/                qml/ (views and parts), src/bridges/ (cxx-qt objects), the `ui` module and its hub, and the
                         EN/FR/AR translations (`i18n/*.ftl`, Fluent, compiled in; ADR-0017), in the keyboard's
                         language, the tray's in the system's (ADR-0020); the `keysTip` and `keysText` bridge calls
                         name a shortcut's keys in the keyboard's language, `layerPageText` the layer's page for
                         readers, and `PageDots.qml` draws the page dots the Next key and the Cycle design share (P6);
                         the chip lane in the top bar, its menu and the paged email list (`WordLane`, `WordMenu`,
                         `WordList`), over the hub's `words_json` (P7); the clipboard panel (`ClipPanel` and its parts)
                         over `clip_json`, its pictures through the `image://clip` provider, never JSON, and its texts
                         in `i18n/clip/` (P8); the Quick-fill panel (`KbQuickFill`, the `QuickFill*` views and the
                         shared `Panel*` parts) over `fill_json`, which holds shown values and is never logged, with
                         its texts in `i18n/fill/` (P9); the selection strip (`SelStrip`, `SelChips`, `SelKey`) over
                         `sel_json`, placed by `sel_at`, texts in `i18n/sel/` (P10); the voice bar and the Voice panel
                         over `voice_json`, texts in `i18n/voice/` and `i18n/cloud/` (P11); the Settings window
                         (`SettingsHost`, `SettingsWindow`, the `Set*` parts) over the `Settings` object's view, the
                         open apps' icons through `image://apps`, texts in `i18n/settings/`, `i18n/rows/` and
                         `i18n/langs/` (P13): docs/architecture/settings.md
  kx-theme/             theme tokens compiled in (tokens/: themes, shape, motion, icons, sounds, panels, snip,
                         settings and their `_icons` files), the look view, WCAG
                         contrast of what the keyboard draws, measured on the face's row height (`row_px`), the
                         high-contrast palette, and the strict reader kx-ui's build checks sounds with; no Qt, so it
                         tests everywhere (ADR-0016); Quick-fill's icons sit in `icons.toml` (P9); the voice bar's and
                         panel's tokens (P11); the Settings window's shape, icons and drawn mock-up checks (P13)
  kx-mod-keyboard/      the board (`board.toml`: rows, widths, scan codes, roles), its boxes at any size, size steps
                         and presets, and the place on screen per DPI; typing: sticky modifiers, legends and each
                         click's route (ADR-0009); the face (board and state JSON, clicks, and the board's row height,
                         `row_px`, for the theme's contrast check) and the language key's Carousel, Cycle and List;
                         `[keyboard]` settings. The side roles `layer` (the Shortcuts key) and `power` (asks the power
                         module over the bus), the layer's generated `shortcut` and `next` cells, the pure `layer.rs`
                         (pages, cells, Next) and the `shortcut_pages` setting (P6); the typed pieces it tells and the
                         picked words it types (P7); the fill key and each fill it types (`run/fill`, `face/fill`),
                         never past `fill_late_ms` or to another app after a Tab (P9); the selection chips' edit keys,
                         sent with nothing held and every latch kept (`run/edit.rs`, P10); dictation (`run/voice.rs`,
                         P11) and the Voice panel as its third panel, whose lines take the keys (ADR-0049); the
                         keyboard's `side`, the gear key's `SettingsOpen` and `KeyboardFace::shortcuts` for the
                         Arrange page (P13)
  kx-mod-layouts/       the Layouts service over the OS layouts (EN/FR/AR + any installed): the shown layout's
                         table (keys from `scans.toml`), the list in the OS order, step and pick; short names
                         in `[layouts]`; `LayoutChanged` names the language, told at start and on `LayoutAsk` (P7)
  kx-mod-mouse/         hold engine (Right-click, Grab), modifier+click (P4); its hook also runs while the pad
                         scrolls, to tell presses (`PointerPressed`) and move the badge (P5), and while an asker
                         (prediction, P7; the selection chips, P10) or an open panel (ADR-0040) wants presses told
  kx-mod-scroll/        the scroll pad: the tap machine (`pad`), the glide (`glide`), the stop rules
                         (`stops`) and the actor, over the `ScrollTarget` port; `[scroll]` (P5)
  kx-mod-power/         the Power key's module: an actor that opens the system's own power dialog over
                         the `PowerDialog` port at each click, each open on a short thread of its own,
                         and tells the keyboard whether it runs; no settings (P6)
  kx-mod-news/          the new-version look (P14, ADR-0111): an actor that asks once a start, plans a look a week
                         (`plan`) and tells a newer version, over the `News` and `WebLink` ports; its addresses are
                         compiled in (`news.toml`); `[news]`
  kx-mod-predict/       word prediction (P7): an actor on its `kx-predict` thread that follows the keyboard's
                         pieces and the focused box, tells the lane, asks the keyboard to type picks (`TypeWord`)
                         and learns, over the tracker (`track`), the scorer (`score`), the learner (`learn`), the
                         email chips (`email`) and the word-pack format (`pack`; the `build` feature's
                         `PackWriter` serves `cargo xtask words` only); it folds with `kx_module_api::text`; the
                         notebook's emails, wiped and never stored (`email/saved`, P9); `[predict]`
  kx-mod-clipboard/     clipboard history (P8, ADR-0034): the `kx-clip` actor over the watch, the kind rules (`entry`,
                         `media.toml`), the limits (`keep`), follow-the-clear and skipped apps (`follow`), the sealed
                         day folders (`store`), search (`find`), the panel and its page (`panel`, `view`), insert
                         (`insert`), the take Paste asks for (`actor/take`, P9) and the media and files threads
                         (`media`); voice's Paste at once (`actor/lend`, its picture's DIB in `actor/lend/dib`,
                         `actor/board`; ADR-0048, ADR-0073); `[clipboard]`
  kx-mod-vault/         Quick-fill (P9, ADR-0038): the `kx-vault` actor over the notebook sealed with the account
                         key, its kinds and labels tables (`kinds`), the entry rules (`entry`), the notebook (`book`)
                         and its blob (`store`), search (`find`), order and By label (`order`), Make one (`make`),
                         the panel and its pages (`panel`, `view`), fills (`fill`), Paste (`paste`), the backup box,
                         memory checks and Bring back (`backup`, jobs on its `kx-vault-box` thread) and the KeePass
                         import (`import`); `[vault]`
  kx-mod-selection/     selection chips (P10, ADR-0041): which keycaps show (`chips`), the strip's show and hide
                         machine (`strip`), the Translate link and its site table (`link`, `sites.toml`) and the
                         `kx-selection` actor over the watch and the link; `[selection]`; Translate's target
                         languages (`langs.toml`) and the question's picks (P13)
  kx-mod-voice/         voice typing (P11, P13.5; ADR-0042 to ADR-0052, ADR-0072): the `kx-voice` actor, its tables,
                         flow, panel, cloud pick, sealed keys and find rows; `[voice]`; each crate's voice parts:
                         docs/architecture/voice.md
  kx-mod-snip/          Snip and screen recording (P12, ADR-0055 to ADR-0060): the `kx-snip` actor, its flow, picking
                         rules and picture editor; `[snip]`; each crate's Snip parts: docs/architecture/snip.md
  kx-crypto/            sealed files: XChaCha20-Poly1305 under a data key the `KeyGuard` port wraps
                         (DPAPI/Keychain/Secret Service); `SealedFiles` backs the `SealedStore` port (P7), and
                         `SealedShelfFiles` the `SealedShelf` port: folders of blobs under a root with its own
                         key, each tag naming the folder (P8); `MemoryStore` and `MemoryShelf` for a hidden run
                         (ADR-0037) and `OsRandom` for the `Random` port (P9); `NoKeyGuard` and `NoDiskRoom`, the
                         key guard and disk room of a system that has none yet (P15)
  kx-test-support/      shared test helpers, golden files, the fake kernel host for module tests; it
                         depends on kx-settings, whose key names its fake settings sink checks as the store does
tools/
  kx-gates/              Windows gate runner (moved from the P1 harness; never shipped); reads kx-gates.toml and,
                         beside it, kx-gates-p3.toml (the P3 gates, the mouse guard and the run-length checks),
                         kx-gates-p4.toml (the test build and P4's gates), kx-gates-p5.toml (G6 on the test build's
                         pad, and the pad's steps in G8, G9 and G10) and kx-gates-p7.toml (G27's word chips, G21's
                         product half and G8's prediction part, on copies it starts with learning off, and the
                         owner-settings sidecar, `[owner_settings] backup`) and kx-gates-p8.toml (G20 on the product,
                         `[g20_product]`, and G8's clipboard part, `[g8_clip]`) and kx-gates-p9.toml (G23 on the
                         product, `[g23]`, test values only) and kx-gates-p10.toml (G19 on the product,
                         `[g19_product]`) and kx-gates-p11.toml (G22 on the product, its bench and the staged edges,
                         `boxed`, and the cloud line, `[g22_cloud]`, on sealed keys the local file's `daily_dir`
                         names) and kx-gates-p12.toml (G24 on the product, `[g24]`) and kx-gates-p13.toml (G7 on the
                         Settings window, `[g7]`, G8's language part, `[g8_lang]`, and Settings' Look section,
                         `[settings_look]`) and kx-gates-shots*.toml (the book's pictures, `[shots]`); uses spike-core
                         widely until its gates are aimed at the product;
                         `capture-layouts` writes the fake's golden layout tables from the layouts installed on the PC;
                         on Linux it runs only `g8 linux`, from kx-gates-linux.toml and `[g8]`'s limits (ADR-0070)
  kx-target-window/      test window that logs every character it receives (CI); a library plus a binary; reads
                         kx-target-window.toml; times its log with the QPC clock from kx-platform-windows;
                         `--layout` switches the session to an installed layout and puts the previous one back
                         when the window closes while it holds the keyboard (gates bring it to the front first);
                         a failed restore logs `# layout-kept`; a killed window leaves the session switched; `--fill`
                         fills it to scroll both ways, `--dpi-unaware` makes it unaware (P5), `--rich` RichEdit (P10)
  kx-test-icons/         the Qt Quick tests' QML plugin: kx-ui's icon provider over the icons the
                         texts test lays out, and the soft shadows' adopter, so the tests draw as
                         the app does
assets/                  fonts, icons and sounds with their licences, compiled into kx-ui (ADR-0016); the word
                         packs in `words/`, with their licence and credits, ship beside the program (P7); the voice
                         detector and check clips in `voice/` ship beside the worker (P11); the app's icon in
                         `icons/app/`
licenses/                licence texts of shipped parts whose package holds none, and the standard ones by SPDX id (P14)
packaging/               what each system's package takes: the icons `cargo xtask icons` makes (P14), which both
                         programs' build scripts link in on Windows and the stage carries on Linux, and Linux's
                         desktop files for the app and for Settings; the Windows installer's Inno Setup script, its
                         texts and its CI checks in `windows/`; the `.deb`'s control files in `linux/deb/`, its software
                         centres' texts beside them, the one command's script and texts in `linux/install.*` with its
                         parts in `linux/*.sh`, and the checks that prove the stage, the package and the command on
                         other Linuxes in `linux/ci/` (ADR-0112); the user agreement in `agreement/` (P14, ADR-0116);
                         and the release's notes and scripts in `release/` (ADR-0120)
site/                    the website's sources, which `cargo xtask site` joins into one HTML file (P14, ADR-0117): the
                         shell, `pages/`, `styles/`, `scripts/`, one `text/<language>.ftl` each, and in `tests/` the
                         page's own tests, stills and times, which only its test page holds
spike/                   tested P1 code, moved out phase by phase (ADR-0014, docs/spike-move-map.md)
xtask/                   cargo xtask: tidy (architecture rules), dco (sign-off check), licences (the licence check and the
                         notices of every shipped part, from `notices.toml`, P14), dist (Windows' installer and portable
                         zip, and Linux's `.deb`, folder and one command, from the checked stage, every value from its
                         table, P14), sbom and release (the list of every shipped part, and the release workflow's
                         steps, ADR-0120),
                         stage (the release app with its Qt files, the word packs, and the worker with its engine parts
                         and voice files; one table per system, PE imports on Windows and ELF RUNPATHs in Qt's own
                         layout on Linux, P15, whose files ask for no version its base lacks, P14; it ships the Visual
                         C++ runtime and the notices, and refuses a file that names the PC that built it, P14),
                         dev-cert / dev-install / check-uiaccess (test builds with uiAccess turned on by the Windows
                         adapter's own switch, ADR-0108), sounds
                         (recipes, import, join; format and RIFF walker from kx-theme), words (P7: source hashes in
                         `words.toml`, wordfreq lists checked against the Hunspell dictionaries; packs from
                         kx-mod-predict's writer, the index, the meter), icons (P14: the `.ico`, `.icns` and Linux
                         sizes from `assets/icons/app/`, and their check), site (P14: the website from `site/` as one
                         page that holds its own rules, refused on any fault, and its tests, stills and times in this
                         PC's own browser without a window, ADR-0117), sign, sbom (P14)
docs/
  adr/                   architecture decision records (never rewrite; supersede instead)
  architecture/          this file's detail sections, one topic each
  superpowers/specs/     design specs
  superpowers/plans/     implementation plans (one per phase or module)
  test-reports/          manual Windows test results
design/                  HTML mock-ups (reference only, never shipped)
.claude/skills/          project agent skills
```

## The kernel contract

The module trait, its lifecycle, services, events and settings: [docs/architecture/kernel.md](docs/architecture/kernel.md).

## Invariants (enforced by `cargo xtask tidy` in CI)

1. `kx-mod-*` crates depend only on `kx-module-api` and pure utility crates. They never depend on each other, on `kx-kernel`, or on any `kx-platform-*`.
2. Only `apps/*` choose platform adapters and modules; an adapter may build on `kx-platform-unix`, which Linux and macOS share (`platform_shared`, ADR-0081). The never-shipped test tools in `tools/` may use both, and `xtask` (`build_tool`) may use a module: `cargo xtask words` writes the packs with kx-mod-predict's writer (tidy D2).
3. Only `kx-platform-*` crates may contain `unsafe`. Every other crate has `#![forbid(unsafe_code)]`. Every `unsafe` block has a `// SAFETY:` comment.
   - Two narrow exceptions: the cxx-qt bridge blocks in `kx-ui/src/bridges/` (ADR-0013), and the never-shipped test tools in `tools/` (ADR-0014).
   - These use `#![deny(unsafe_code)]` with a scoped allow instead of `forbid`. Tidy enforces this for `tools/` and for `kx-ui`, where rule F3 refuses `unsafe` outside `src/bridges/` and any block without a `// SAFETY:` comment.
4. The `keyxtend` app has **no HTTP/TLS dependency**. `cargo tree -p keyxtend` must not contain `reqwest`, `hyper`, `ureq`, `rustls`, `native-tls` or `kx-platform-net`, which only the worker's `fetch`, `speech-net` and `news` jobs use (ADR-0042, ADR-0047, ADR-0111), never its `record` and `pick` jobs (ADR-0056).
5. The `keyxtend` app never decodes untrusted images, audio or documents. Those crates may appear only in `keyxtend-worker`.
   - The worker is the only PNG and DIB decoder and the only reader of backup boxes and KeePass files, and tidy D4 (`banned_media`) keeps `png`, `fdeflate`, `age` and `keepass` out of the app's tree (ADR-0034, ADR-0038).
   - The worker's `voice` job hears the microphone for dictation and alone runs the speech engine, so D4 keeps `cpal`, `alsa`, `transcribe-cpp` and `transcribe-cpp-sys` out of the app's tree too (ADR-0042).
   - The app freezes the screen as raw pixels and decodes no file. The worker's `record` job alone records the screen, hears sound for a video and loads the video encoders, and its `pick` job alone shows the system's file dialogs, so D4 keeps `kx-platform-record` out of the app's tree (ADR-0056).
6. No module logs typed text, learned words, emails, clipboard content, secrets or transcripts. Such values travel as `Redacted<T>`.
7. Every new dependency passes `cargo deny check` (licences that allow a closed, sold app: ADR-0030 and `deny.toml`) and is recorded in `THIRD_PARTY.md` if it ships data, fonts, models or icons.
   - No outside code is merged, and the licence-key check and signing secrets never enter this repository (ADR-0030).
8. UI never needs scrolling or dragging to operate. Every list is paged, with 5 rows per page (spec §3.3). UI reviews check this.
9. **Nothing hardcoded.**
   - Timings, sizes, speeds and limits live in the settings schema defaults.
   - Colours, fonts, spacing, motion, icon names and sounds live in theme tokens (`crates/kx-theme/tokens/`: `themes/*.toml`, `shape.toml`, `motion.toml`, `icons.toml`, `sounds.toml`, `panels.toml`, `snip.toml`, `settings.toml` and their `_icons.toml` files).
   - User-visible text lives in translation files.
   - OS mappings live in adapter tables.
   - `kx-review` checks this.
10. Files ≤ 400 lines (aim ≤ 300), functions ≤ 40 lines, and doc comments of one or two sentences. `xtask tidy` warns about file length.
11. Only tools, dev-dependencies and test-only crates may use `kx-test-support` and `kx-platform-fake` (tidy D5). No shipped crate depends on them.
12. No package turns on a crate feature that `banned_features` in the root `Cargo.toml` lists (tidy D6). Today that is toml's `unbounded`, which lifts the nesting limit that keeps a settings file from overflowing the stack.
13. Nothing in the app's normal-dependency tree turns on a feature that `build_only_features` lists (tidy D7). Today that is kx-theme's `files` (the asset readers and the WAV reader), which only kx-ui's build and tests and xtask turn on, so the uiAccess app parses no media (invariant 5), and kx-mod-predict's `build` (the pack writer), which only xtask turns on.
14. Product code in `apps/` and `crates/` starts no process with `std::process::Command` or `QProcess` (tidy F4, `banned_spawns`). A worker starts through the platform's spawner (`WinSpawner`), which lowers its rights and lets it inherit only its pipes; tests, test modules, build scripts and `tools/` may start processes.
15. The worker's jobs stay apart (tidy F5, `apart`): no file of its `src/voice` names `kx-platform-net` or `kx-platform-record`, none of its `src/record` names `kx-platform-net` or `transcribe-cpp`, none of its `src/fetch`, `src/net` or `src/news` names `cpal`, `transcribe-cpp` or `kx-platform-record`, and none of its `src/pick` names `kx-platform-net`, `cpal` or `transcribe-cpp`. F5 reads names only (`docs/security/keyxtend-worker.md`).
16. The app's QML makes no list out of an object's names, by `Object.values`, `Object.keys`, `Object.entries` or a for-in loop (tidy F7, `name_walks`). The compiled QML sorts them by name, while the uncompiled Quick tests keep the source's order; a list is written out as an array.

**CI** (`.github/workflows/ci.yml`):
- Windows builds and tests everything with Qt and runs the Qt Quick tests.
- The Windows stage has a job of its own on Windows Server 2022, the release's machine, whose Visual Studio 2022 has the C++ runtime that ships. It installs the pinned Vulkan SDK for the staged worker's card part.
- Windows sets `KX_LIVE_CLIPBOARD=1`, so the adapter's live clipboard tests run there; elsewhere they are ignored, as they overwrite the real clipboard (`ci_opts_in_to_these_tests` pins the line).
- Windows also lints and tests the gate-only builds in steps of their own: the app's `gate-input` and `gate-voice`, the adapter's `sim-input`, the worker's `gate` and kx-gates' `voice`; the stage refuses their flags (ADR-0027).
- Windows also lints the app with the scroll module's feature off, so the scroll module stays optional.
- Linux builds and tests everything with Qt, the worker with its processor engine and its microphone included, and kx-ui also without Qt, and runs the Qt Quick tests offscreen (P15, ADR-0101).
- The Linux stage has a job of its own in an Ubuntu 22.04 container, the oldest Linux it starts on, and the stage refuses a build that asks for a newer one. It makes the `.deb`, the folder and the one command from it. Fedora, Arch and Debian containers then install, start, update and remove KeyXtend by the one command (`packaging/linux/ci/command.sh`), and the Debian one also by the `.deb` alone (`deb.sh`); both start it with `start.sh` (P14, ADR-0112).
- macOS (Apple silicon, `macos-26`) builds and tests everything with Qt, the app over `kx-platform-macos` and the worker with its processor engine included, and runs the Qt Quick tests offscreen (P15, G15's build half). Each job's package lists name every workspace package once (`.github/actions/packages`).

**A release** (`.github/workflows/release.yml`, ADR-0120): a pushed version tag builds every file on GitHub's machines, without a cache, and leaves them in a signed draft that only a person publishes. The tests in `xtask/src/dist/release/tests` hold the workflow to the tables and to its rights.

## Cross-cutting patterns

- **Hexagonal (ports and adapters).** Logic depends on traits, and adapters implement them per OS. Swapping the toolkit, or Windows for macOS, touches adapters only.
- **State machines as enums** with explicit transitions, for the keyboard, hold engine, scroll and voice session. Time is always injected through a `Clock` trait, so tests are deterministic.
- **Actors for long-running work.** A module that owns a thread exposes a cloneable handle that sends messages. The thread ends when the last handle drops, or on a quit message where an adapter holds a sender too (prediction's box watch). No cycles of bounded channels.
- **No global mutable state.** The service registry, owned by the kernel, is the only "global". The one exception is the set-once hub `kx_ui::install` hands to the QML objects (ADR-0018). State a Win32 callback needs, kept inside the Windows adapter behind a port (per-thread window state, the COM apartment's set-once flag, the entry watch's one kept entry), is not app state. A lazy constant computed once from compiled-in data, such as `kx-ui`'s `theme_ids` memo, is not state, nor is a debug-only test flag or counter that release builds lack (`kx-ui`'s `CAPS_FLIPPED` churn flag, the `Ui` wake counters).
- **Errors:** `thiserror` enums in libraries and `anyhow` only in `apps/*`. Never panic on user input or IPC input.
- **UI binding (Qt, ADR-0013):** Rust decides and QML only draws and forwards clicks. Each view has one cxx-qt bridge object (`#[qml_element]`): read-only settings as constant properties, state as small properties or JSON it redraws from, and invokables for clicks. Accessible roles and names go on every control from day one.
- **UI hub (`kx-ui`).** QML makes the bridge objects without arguments, so they reach the app's `Hub` through `kx_ui::install`, set once before QML loads (ADR-0018). Adapter threads wake the Qt thread through cxx-qt's queue, never blocking. Try again and Quit go to the app through a request queue it drains on its own thread; Quit, from the user or a second copy, is the last request, and the queue then ends.
- **IPC:**
  - The platform's spawner starts each worker, which inherits only its two anonymous pipe ends. The worker connects to nothing else, except the `fetch` job, which reaches only the HTTPS hosts its models table row lists (ADR-0042), the `speech-net` job, which reaches only its service row's HTTPS host or the typed Custom host and follows no redirect (ADR-0047), and the `news` job, which reaches only the host of one compiled-in address, after the user's yes or a click on Look now (ADR-0111).
  - If a named pipe is ever needed: user-SID ACL, `first_pipe_instance`, `reject_remote_clients`, and a check of the client's image path and signature.
  - Frames have size limits and every field is checked; one request at a time within a deadline bounds the rate, and a streamed job's notes wait in its pipe once two are unread (`IN_FLIGHT`, ADR-0042). Property tests stand in for fuzzing until the nightly toolchain is allowed (`docs/security/kx-ipc.md`).

## Qt window rules (ADR-0013)

Window flags, the window guard, owners and drawing: [docs/architecture/qt-windows.md](docs/architecture/qt-windows.md).

## Windows made on first use (P13, ADR-0068, ADR-0066)

- A host (a Loader) makes a window only at the first hub state that shows it, read in one place per window (`SelNames.shows`, `VoiceNames.shows`, `SnipNames.shows`). Its first show waits a loop pass, so its shadow shows first.
- **Kept once made:** the Settings window (`SettingsHost`, made at its first ask and hidden at each close; the hub keeps its page and place), the notice banner (`NoticeHost`), the selection strip (`SelHost`) and the dictation bar (`VoiceHost`). The hub wakes a new `Ui` object while a notice waits or shows, so a banner made again misses none.
- **Freed again:** Snip's windows once a snip ends (`SnipHost`, `SnipNames.rests`).
- `GiveBack.qml` gives freed memory back after the window's `[ui]` wait (`settings_give_back_ms` after Settings' close, `snip_give_back_ms`, and `clip_give_back_ms` for the clipboard panel), unless the window opens again first. A language change gives memory back too.

## Modules and platforms

- [The scroll pad (P5, ADR-0029)](docs/architecture/scroll-pad.md)
- [Word prediction (P7, ADR-0032, ADR-0033)](docs/architecture/prediction.md)
- [Quick-fill (P9, ADR-0037, ADR-0038, ADR-0039)](docs/architecture/quick-fill.md)
- [Selection chips (P10, ADR-0041)](docs/architecture/selection.md)
- [Voice typing (P11 and P13.5, ADR-0042 to ADR-0052 and ADR-0072)](docs/architecture/voice.md)
- [Snip and screen recording (P12, ADR-0055 to ADR-0060)](docs/architecture/snip.md)
- [The Settings window (P13, ADR-0063 to ADR-0071)](docs/architecture/settings.md)
- [Platform notes](docs/architecture/platforms.md): each concern on Windows, macOS and Linux.
