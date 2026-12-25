# Security note: kx-platform-linux

- **Owner:** product owner
- **Last review:** 2026-12-25 (P14: crash files without our memory, from the code); 2026-12-20 (P14: the settings manager's list, against `x11/screens.rs`); 2026-12-17 (P15, the power dialog, the scroll target, the clipboard, the box watch, the backup's places and Snip, from the code); 2026-12-18 (the spare wrap key, from the code); 2026-12-18 (KDE's clipboard through Wayland's data control, from the code); 2026-12-18 (the selection chips and the mouse hook, from the code); 2026-12-18 (voice typing's hosts and the away watch, from the code); 2026-12-18 (Wayland's dead keys and Caps Lock taps, the box in front before the watch and the empty clipboard, from the code); 2026-12-18 (an independent read of the code, whose eight findings are fixed); 2026-12-19 (the mouse hook, by an independent reader, whose six findings are fixed, ADR-0107)
- **Status:** Draft
- **Scope:** `crates/kx-platform-linux`: the Linux adapter's clock, folders, `ships.toml`, memory, disk room and key guard, the session read, Qt's X11 platform, the X11 window guard and screens, X11 typing, layouts and shortcuts, Wayland typing through the RemoteDesktop portal and EIS, the tray, the system look, links and folders through the OpenURI portal, the desktop's power dialog, the scroll target, the clipboard, the focused-box watch, the selection chips, the mouse hook, the backup's places and Snip's screens and dialogs (P15). Every other port is `kx_platform::absent`, covered in `kx-platform.md`.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The adapter grants no capability; the kernel checks each module's own. | N/A |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The program's path and the per-user folder (`XDG_DATA_HOME` when it is an absolute path, else `.local/share` in `HOME`) | Sensitive (paths hold the account name) | Memory, in `AppDirs`; `DirsError` names no path | N/A | The session |
| The modules Linux offers (`ships.toml`) | Public | Compiled into the program | No | Built in |
| The wrap key that seals each sealed store's data key (`LinuxKeyGuard`) | Secret | One item in the user's login keyring through the Secret Service; its label, attributes and collection alias are in `keyguard.toml`. While the keyring is missing or locked, the spare: `keyguard/wrap.key` in the data folder, mode 0600 in a 0700 folder (ADR-0097). In memory only as `Zeroizing` while a key is wrapped or unwrapped | By the keyring; the spare is not | Until the user deletes the item or the spare; the store's key file then stays unreadable, never replaced |
| A wrapped data key | Secret, sealed | Each store's `sealed.key`, as on Windows | XChaCha20-Poly1305 under the wrap key, bound to `aad` | As the store |
| A folder's mount point and free bytes | Sensitive (a mount point can hold the account name) | Memory, for one call | N/A | One call |
| The session kind and desktop (`Session`) | Public | Memory, on `LinuxPlatform` | N/A | The run |
| Other windows' ids, process ids, machine names, types and states; the active window | Sensitive (which apps run) | Memory: the guard keeps only its own windows and the last typable one's id | N/A | The run; never logged, never a title |
| Monitor rects, work area, `Xft.dpi`, and whether the desktop's settings manager gives the DPI | Public | Memory, for one call | N/A | One call |
| Typed text, its press plan and a borrowed keycode's character (`X11Injector`) | Secret (what the user types) | Memory, for one call; `Op`, `Sym` and the plans print no key or character in `Debug` | N/A | One call; the borrowed keycode is given back at the end, or by the undo after a cut |
| Each layout's XKB names and compiled keys (`LinuxLayouts`), the home folder's path for the file manager (`LinuxShortcuts`) | Public; the path is Sensitive (it holds the account name) | Memory: the keymaps kept by their names; the path for one call, sent only to the session bus's file manager | N/A | The run; one call |
| The RemoteDesktop portal's restore token (`WaylandInput`) | Secret (it reopens the keyboard session without asking) | The data folder's `wayland-token` (`wayland.toml`), mode 0600, opened through the folder's handle, never through a link; in memory as `Redacted` | No | Until the next start, which replaces it, as each token is single use; a refused or missing token removes the file |
| Typed text and its press plan on Wayland (`EisInjector`), and the compositor's keymap and modifiers | Secret (what the user types); the keymap is Public | Memory, for one call; the keymap while the compositor's keyboard device lives. A letter with no key goes as its dead key and letter, or with Caps Lock tapped before and after it (ADR-0104) | N/A | One call; the device's life |
| The tray's picture and tooltip (`LinuxTray`) | Public | Memory, on the `kx-tray` thread; served to any client of the session bus as the StatusNotifierItem's properties | N/A | While the icon lives |
| The system look: dark or light, the accent colour, reduced motion and the locale variables (`LinuxLook`) | Public | Memory, for one read or on the `kx-look` thread | N/A | One read; the watch's life |
| A link to open, or a folder's path held as an `O_PATH` handle (`LinuxWebLink`, `LinuxReveal`, `LinuxFolderReveal`) | Sensitive (a path holds the account name) | Memory, for one call; sent only to the session bus's OpenURI portal, the folder as a handle, never as text | N/A | One call |
| Where the pointer came onto the keyboard, and the window it left (`LinuxScroll`, `Entries`) | Public | Memory: the last entry alone | N/A | Until the next entry or the watch ends |
| The clipboard's contents, read or written (`LinuxClipboard`, `LinuxClipboardWriter`; on KDE Wayland `WaylandClipboard`, `WaylandClipboardWriter`, ADR-0098) | Secret (anything the user copies) | Memory only, as `Redacted`; what the history keeps is the module's. Neither X11 nor the compositor keeps a copy, so a write of ours stays in memory to answer for it; on Wayland each transfer is a pipe of our own | N/A | One read; a write until another copy or the end of the run |
| The copying app's program name, on X11 | Sensitive (which apps run) | Memory, handed to the module with the copy; never logged | N/A | One copy |
| The few words before the caret of the box in use (`LinuxFieldWatch`) | Secret (what the user types) | Memory, as `Redacted`, for one read; never logged | N/A | One read; what the module learns from it is its own |
| The focused box's selection: its kind, whether it holds text and its line boxes; its text at Translate's click alone, and a one-line box's first `[hidden] look` characters to find a password's marks (`LinuxSelectionWatch`, ADR-0099) | Secret (what the user selected); the boxes are Sensitive (they show where the user works) | Memory: the text as `Redacted` for one read, capped by the module, and the looked characters dropped at once; the boxes in `SelSpot`, whose `Debug` hides them. Never logged | N/A | One look or one read |
| Each mouse's moves and presses, the X server's pointer place and the window under it (`LinuxPointerHook`, ADR-0100) | Sensitive (where the user clicks can show what they enter, as on an on-screen PIN pad) | Memory on the hook's thread, for one event; `PointerEvent` and `PointerAct` hide every point in `Debug`. Never logged | N/A | One event |
| The one-time udev rule (`70-keyxtend-input.rules`) | Public | `/etc/udev/rules.d`, written once by the system's password window from the program's own text (`pointer.toml`) | No | Until the user deletes it |
| A place's path and a disk's name (`LinuxPlaces`) | Sensitive (they hold the account name) | Memory only, in `Redacted`; `Drive` has no `Debug`. Never logged | N/A | One call |
| A backup box's sealed bytes | Sensitive: already locked | Memory for one read or write; the box's file in the place the user picked | `age`, by the worker | Until the user deletes it |
| The focused element's app name on the bus and its path, and each app's process id | Sensitive (which apps run) | Memory: the last element and the last app alone; the module gets a hash of them | N/A | Until the next focus change |
| The frozen screens (`LinuxDesk`) | Secret (anything on the screen) | Memory, in `Shot`s that print redacted; on Wayland first in the portal's own PNG file, read once and deleted at once, whatever it holds | N/A | The snip |
| Where a snip is saved (`PortalDialogs`) | Sensitive (a path holds the account name) | Memory, for one ask; never logged | N/A | One ask |
| The processor's real cores and the memory in all and free (`LinuxHardware`) | Public | Memory, for one read | N/A | One read |
| The models folder's path, its drives' names and free bytes (`LinuxDisk`) | Sensitive (a path holds the account name) | Memory, the drives in `Redacted`; never logged | N/A | One call |
| Whether this session is locked and the PC goes to sleep (`LinuxAway`) | Public | Memory, for one note | N/A | One note |
| This copy's entry for the start at sign-in (`LinuxSignIn`, ADR-0110) | Sensitive (the path may hold the account name) | `keyxtend.desktop` in the person's autostart folder, written or deleted only by their click; the package's is only read. Never logged | No | Until turned off |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| `XDG_DATA_HOME` and `HOME` from the environment | Only an absolute path is used; anything else falls back or fails to start | One read at start | No: pure rule, unit-tested |
| The running program's path | Must name a folder | One read at start | No |
| `ships.toml` | Compiled in; the shared parser refuses an unknown or repeated module id and any other key | Built in | No: unit-tested |
| The ending mark (`ending.pid`) | Digits alone; that process is ended only when it is not this one and runs our own program as our user, checked after a pidfd holds it | 11 bytes | No: unit-tested parse |
| `/proc/self/mountinfo` | Kernel text; a line that does not read gives no name | Small, kernel-made | No: fixtures and proptest |
| `XDG_SESSION_TYPE`, `WAYLAND_DISPLAY`, `DISPLAY`, `XDG_CURRENT_DESKTOP` (names in `session.toml`) | Compared only; no display gives a plain error and the app ends | One read at start | No: table-driven tests |
| The caller's `QT_QPA_PLATFORM` | A non-empty value is kept, with a warning that holds no value; else `xcb` from `qt.toml` | One read before Qt starts | No: unit-tested rule |
| X server replies and the root's `PropertyNotify` events (`x11rb`) | Typed by `x11rb`; a property of another format reads as missing; the settings manager's list (`_XSETTINGS_SETTINGS`) is only searched for the DPI's name, never parsed | `read_longs` per property; raises bounded by `LiftCap`; a broken connection is replaced at the next call | No: pure plans and orders, proptest; Xvfb tests |
| Secret Service replies (`oo7`) | From the session's own bus, which `DBUS_SESSION_BUS_ADDRESS` names and zbus follows even to a `tcp:` address; D-Bus types checked by `oo7`; a secret that is not exactly one key long is skipped; only an unlocked collection is read, so no prompt is asked for | One connection a run on the guard's own thread; a caller waits `wait_ms` at most, and after an unavailable answer later calls fail at once | No |
| The root's `_XKB_RULES_NAMES`, the XKB state and the core keyboard mapping (`x11rb`) | Names split on NUL and `,`; a layout or variant outside `name_chars` from `layouts.toml` refuses the names, rules or a model outside it read as empty, and an option outside it and `option_mark` is dropped; xkbcommon compiles only names, never a keymap file from the server | One property read and one mapping read per call | No: unit-tested parsers |
| KDE's `kxkbrc` in `XDG_CONFIG_HOME` (absolute) or `HOME/.config` | Read only when `Use=true`; a layout or variant outside `name_chars` is skipped at its place | `max_bytes` from `layouts.toml` | No: unit-tested parser |
| GNOME's input sources from the XDG settings portal, and KWin's `setLayout` and `getLayout` answers (`zbus`) | D-Bus types checked by zbus; sources other than `xkb`, and names outside `name_chars`, are skipped | `timeout_ms` from `layouts.toml` per call; the list is kept `list_ms`, and after the first answer the portal and KWin are asked again on their own thread (`kx-layouts`), so a key press never waits on it | No: unit-tested routing over fakes |
| `/proc/<pid>/exe` of the window in front (`_NET_WM_PID`) | Only its file name is kept, for the `key_apps` setting | One link read per call | No |
| The keyboards' Caps Lock lights in `/sys/class/leds` (`wayland.toml`) | Only folders whose name ends as the table says, and only whether the level is off; the kernel lets any user read them | One small kernel file per keyboard at each read | No: unit-tested over a stand-in folder |
| The `wayland-token` file | Read only when the data folder is ours with no group or other write bit and the file is ours alone (no group or other bits), both checked through handles; one word of `chars`, else no token is sent | `max_bytes` from `wayland.toml` | No: unit-tested rules, symlink and mode tests |
| RemoteDesktop portal replies (`ashpd`) and the EIS socket it hands over | D-Bus types checked by zbus; an interface below `version`, a refusal, a missing portal or a late step turns Wayland typing off until the next key asks again (ADR-0093), logged by kind | Each call, and the session and device steps that answer at once, wait `wait_ms`; the user's answer to the system's dialog has no limit, on its own thread (`kx-wayland`), while typing answers `Refused` with nothing sent; the last handle going ends that wait and the thread | No: unit-tested bounds |
| Calls to our StatusNotifierItem (`zbus`) from any client of the session bus | Only our item path and the names in `tray.toml` answer; a click's arguments must read as two `i32`, else nothing is told; other calls get `UnknownMethod` | One call at a time on the `kx-tray` thread; the icon's show waits `wait_ms` at most | No: unit-tested call mapping; live tests of a malformed click |
| The watcher's `NameOwnerChanged` (`zbus`) | Only the watcher's own name, matched by the bus; a new owner gets the item registered, at first start or again, with no answer awaited | One signal per restart | No: unit-tested rule |
| The settings portal's `ReadAll` and `SettingChanged` (`zbus`) | Only the `org.freedesktop.appearance` keys in `look.toml` are read; a value of another type, or an accent outside 0 to 1, reads as unset | `read` runs on its own thread and the caller waits `wait_ms` at most, as does the watch's start; no look is told before a `ReadAll` answered; each signal is one small value | No: unit-tested mapping |
| `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG` (names in `look.toml`) | The first name, cut at `.` or `@`, with `_` turned into `-`; only ASCII letters, digits and `-` are kept, and `C` and `POSIX` are skipped | One read per look | No: unit-tested rule |
| The OpenURI portal's answer (`zbus`) | A missing portal or method reads as unavailable, any other D-Bus error as refused; the portal's own dialog is the system's | Each call waits `wait_ms` | No: unit-tested mapping |
| The bus's word on the power dialog's program (`LinuxPower`, `zbus`) | A name that neither runs nor can start reads as unavailable, any other error as failed; the dialog itself answers nothing | Joining the bus and starting the program wait `wait_ms`; the ask asks for no answer | No: unit-tested mapping; live stand-in tests |
| A folder to show (`LinuxReveal`, `LinuxFolderReveal`) | Absolute only; Reveal opens it through links. Folder reveal checks each part from the root is a real folder (`kx_platform::folder`), opens it with `openat2` and `RESOLVE_NO_SYMLINKS`, so no part can have turned into a link since, and refuses it when `fstatfs` names a disk `open.toml` lists (network, FUSE, FAT, exFAT, optical). Both hand the portal an `O_PATH` handle without `O_NOFOLLOW` | One open per call | No: shared rule unit-tested; symlink, flag and fake-portal tests |
| EIS events (`reis`): seats, devices, the keyboard's XKB keymap and its modifiers and group | Typed by reis; only an XKB keymap of at most `max_keymap` bytes is read, from offset 0 without mapping it, and compiled by xkbcommon with no environment names and no include paths, so it can name no file; a keymap that does not compile gives no keyboard | The handshake and each write wait `wait_ms`; a write that cannot finish shuts the socket and drops the keyboard; the thread watches its end beside the socket | No: unit-tested keymap and state rules |
| X11's motion and crossing events on the keyboard, and the pointer's place (`LinuxScroll`) | Typed by `x11rb`; a place comes from X11 alone and is pushed outside our keyboard, and a target of ours is refused | One note kept; a turn is at most `most` notches (`scroll.toml`) | No: pure rules unit-tested; Xvfb tests |
| Copies from any app (`LinuxClipboard`): the targets, the sizes and the bytes | A copy with the password managers' hint, or whose hint cannot be read, is left alone; each size is asked first, and pictures and rich text go raw to the module, which decodes pictures in the worker | The history's own cap on all parts together, counted again as pieces arrive; `reply_ms` per answer or piece (`clip.toml`) | No: unit-tested rules; Xvfb tests with an app that never answers, one past the cap and a marked copy |
| Copies from any app through Wayland's data control (`WaylandClipboard`): the offer's mime names and each pipe's bytes | As on X11, from the same rules; only `most_mimes` names an offer kept, and only names `clip.toml` reads are asked for. Each read stops past the cap and one byte | The history's cap; `reply_ms` per piece; one pipe at a time on the watch's own thread | No: unit-tested pipes and names; tests in the KDE test PC, one with a GTK app |
| Pipes another app asks of our copy (`WaylandClipboardWriter`) | Only a mime name our current copy offers gets its bytes; one for a copy since replaced is closed unfilled | `reply_ms` per piece, written without blocking | No: unit-tested pipes; tests in the KDE test PC |
| Copied file lists (`text/uri-list`) | Only `file` URIs of this computer with sound `%XX` and no NUL give a path | As the copy | No: proptest, both ways (`uri.rs`) |
| Copied paths to look at, and `/proc/self/mountinfo` | A path whose deepest mount is a network or FUSE disk is never touched; without the kernel's list none is | One read of the list per look | No: unit-tested over fixtures |
| Focus events and answers from any app on the accessibility bus (`LinuxFieldWatch`, `zbus`) | D-Bus types checked by zbus; an element that does not tell its role and states is of unknown kind and asked again a few times (`looks.toml`), and only a text box that says it has the focus is read. A password role, letters shown as marks in a box of one line, or a terminal is never read further | A read asks at most `read_chars` characters and every step ends by the shared run's own limit; joining waits `join_ms` (`a11y.toml`) | No: unit-tested rules; live tests with a stand-in app |
| The kernel's list of mounts and `HOME`, for the backup's places (`LinuxPlaces`) | Kernel text as for the disk room; `HOME` only when absolute. An entry that hides, a link or a pipe is never listed or opened, and the data folder, above or below it, is refused | `max_listed`, `max_subfolders` and the read's own cap (`kx-platform`'s `places.toml`) | No: shared rules unit-tested on every system |
| X11's pixels (`GetImage`) and the Screenshot portal's answer (`LinuxDesk`) | The X server's pixel layout must be the plain 32-bit one. The portal's file must be a local, plain file and no link; the media worker alone decodes it, and its bitmap's header and length must fit | `shot_cap_mb` on X11; `most_mb` for the file and the bitmap on Wayland, `shot_s` for the user's answer (`snip.toml`) | No: unit-tested cuts and refusals; Xvfb tests over real pixels |
| The FileChooser portal's answer (`PortalDialogs`) | One `file` URI, checked by the rules every system shares (`CheckedFileAsk`): absolute, the asked kind, never in our own unsaved folder | `dialog_min` | No: unit-tested |
| Other apps' asks for our copy (`SelectionRequest`) | Only the targets we offer answer, to the window that asked; anything else is refused | `piece` bytes per answer, `sends` large transfers at once, the oldest dropped | No: unit-tested transfer rule; Xvfb tests |
| `/proc/meminfo` and the processors' `topology` in `/sys` (`voice.toml`) | Kernel text; a line or a file that does not read is left out, and without cores every thread counts | Small, kernel-made | No: unit-tested over stand-in text and folders |
| A model file to check (`LinuxDisk::sha256`) | Opened without following a link at its end nor waiting on a pipe; only a plain file is read, and one whose size changed while it was read is refused | Read in pieces of `MAX_SOUND_BYTES` | No: unit-tested with a link, a pipe and a folder |
| logind's answers and signals on the system bus (`LinuxAway`, `away.toml`) | D-Bus types checked by zbus; signals count only from logind's own name, for this session's path or the manager's, and only the lock flag and the sleep signal give a note | `wait_ms` per call; a watch that cannot start is `Unavailable` | No: unit-tested notes; live tests with a stand-in logind |
| The sound service's answers (`LinuxSpeaker`, `mic`; PipeWire or PulseAudio) | From the user's own socket, which `PULSE_SERVER` or the runtime folder names; parsed by the `pulseaudio` crate in safe Rust. Only the stream's fill and whether a source echoes a speaker are read | `sound.toml`'s wait on each step; the mix writes what the service asks for, at most a clip | No: unit tests with a stand-in service |
| The autostart entries named `keyxtend.desktop`, and `XDG_CONFIG_HOME`, `XDG_CONFIG_DIRS`, `XDG_CURRENT_DESKTOP` and `PATH` (`signin.toml`, ADR-0110) | Only absolute folders are used. The first entry found is read for its command's program and its off keys, compared with this copy, and never run | `max_bytes` of an entry | No: proptest of the command both ways and of any text; unit tests in a folder of their own |

## Threats (STRIDE-lite)
- **Spoofing:** the clock, folders and ships table talk to no other process; the ports below say what each one reaches.
- **Tampering:** a changed environment variable moves the per-user folder; it is the user's own account, as on Windows' known folder.
- **Logging / repudiation:** the adapter logs only fixed texts and fault kinds, never a path, a title, a window id, a key or typed text.
- **Information disclosure:** paths stay in memory and never reach an error message or log. A crash file holds almost none of our memory, only what the processor's registers held (`crash.rs`, [keyxtend.md](keyxtend.md)).
- **Denial of service:** a missing home folder stops the start with an error, never a panic.
- **Elevation:** no new privileges; the `unsafe` blocks are listed per port below.

### Memory, the disk room and the key guard (P15)
The one running copy and the calendar are in `kx-platform-unix.md`, as macOS shares them.
- **Information disclosure:** nothing secret is logged; the guard logs only its fault's kind. While the keyring is unlocked, any unsandboxed program of the same user can read the wrap key, as any of them can unwrap DPAPI data on Windows.
- **Information disclosure, the spare (ADR-0097):** while the keyring is missing or locked, the spare wrap key lies on disk, so whoever reads the disk or a portable copy's data folder can open what it wrapped. It is never made while the keyring answers.
- **Denial of service:** no Secret Service, no login collection or a locked one gives the spare, never a prompt; one slower than `wait_ms` or any other fault gives `Unavailable`, so each sealed store keeps memory alone with its notice; a hung one then rests `rest_ms`, so start-up pays one wait, and "Try again" asks the store anew.
- **Elevation:** one `unsafe` block, with its `SAFETY` note: `malloc_trim` in `memory.rs`; every other system call goes through `rustix`'s safe calls.

### The session, Qt's platform, the window guard and the screens (X11, P15)
- **Spoofing:** X11 lets any client of the display read every key press and the screen, and send fake input, so any X11 program on the same display can read what KeyXtend types there. Wayland apps are kept apart; X11 cannot be.
- **Tampering:** any client can restack our windows or change their properties; the guard writes back what is missing and lifts them again, bounded by `LiftCap`. One of ours that shows is put in its place once, so no loop can start there.
- **Tampering, Settings' class (P14):** the taskbar button writes the class and desktop file name of `x11.toml` on our own window alone, found by our process id and its title; any client could write them again, and the worst is a wrong icon or group.
- **Information disclosure:** the guard reads other windows' ids, process ids, types and states, never their titles or contents; logs never hold typed text, a title or a window id.
- **Tampering, unmanaged windows (ADR-0080):** X11 keeps them over every managed window, so one that stayed shown would cover a system dialog; each hides with its feature and a press outside the keyboard still reaches the app under it.
- **Denial of service:** a client that keeps covering our windows costs at most `LiftCap`'s raises before a pause, and a full-screen window or a notice, which lie above our layer, is never fought; a missing window manager falls back to direct stacking and the whole monitor.
- **Elevation:** no `unsafe` code; the app sets Qt's platform through kx-ui's one environment setter before it starts any other thread, and the guard's watch and pause threads (`kx-x11-guard`, `kx-x11-resume`) start later.

### Typing, layouts and shortcuts (X11, P15)
- **Spoofing:** XTest lets any client of the display send fake keys, so the keys KeyXtend sends look like any other program's; X11 has no way to mark them as ours.
- **Tampering:** a character outside the keymap borrows the highest empty keycode for one press, and a same-display client could change it in that time. Every plan ends by giving the keycode back, and a cut plan runs its undo, which lets go of held keys and gives the keycode back.
- **Information disclosure:** any X11 client can read the keys we send and the borrowed keysym, as it can read the physical keyboard. The adapter never logs a key, a character, an id or the home path.
- **Denial of service:** each D-Bus call waits its table's bound (`bus_timeout_ms` for shortcuts), and the file manager's and KDE's Emoji Selector's calls ask for no answer, so a slow start never blocks the keyboard; a missing portal, KWin, file manager or Emoji Selector reads as nothing there. Super tapped alone waits on a thread of its own for the click to end, `limit_ms` at most, then is dropped.
- **Elevation:** no `unsafe` code; xkbcommon's FFI sits inside the `xkbcommon` crate. The system monitor is one of `shortcuts.toml`'s absolute paths, with no argument and no text of the user's, started by the user's own systemd, so it runs with the session's rights and environment and none of ours.

### Typing, layouts and shortcuts (Wayland, P15)
- **Spoofing:** the system asks the user in its own dialog before any key goes out, and only the compositor sees our EIS keys, from a device of their own. The restore token lets a later start skip that dialog, so it is kept owner-only and never logged.
  - The Remote Desktop portal first hears our menu entry's name, `keyxtend` (`bus/name.toml`), and files the person's yes under it; an older one reads it off our systemd unit, which the first question waits for (`most_ms`). It holds nothing of theirs, and a program that gives the same name is the same user's own, which could start us as well.
- **Tampering:** a same-user process can replace or remove the token file; the worst is a new dialog, or a token the portal refuses, which also asks again. A file not ours alone, or one reached through a link, is not read.
- **Information disclosure:** Wayland apps cannot read the keys we send. The adapter logs only fixed texts and fault kinds, never the token, a key or a character; reis prints every EIS message, keys included, to standard error when the `REIS_DEBUG` variable is set, as any same-user process that sets our environment could also read our memory.
- **Denial of service:** each portal call and step that answers at once, the handshake and each write wait their bounds from `wayland.toml`. A write the compositor does not take in time shuts the EIS socket, so the compositor removes our device and lets go of any key it held, such as Ctrl or Shift; the next key then asks for a new link. A refusal, a missing portal, a late step or a link the desktop ended leaves the `kx-wayland` thread resting until a key or a scroll wants it, which waits `back_ms` at most; one ask runs at a time, nothing asks on its own, and the thread ends when the last handle goes.
- **Elevation:** no `unsafe` code; the EIS client is pure Rust and the socket's system calls go through `rustix`.

### The tray, the system look, links, folders and the power dialog (P15)
- **Spoofing:** any client of the session bus can call our item's `Activate` or `ContextMenu`, as any program can post a click to the tray on Windows; the worst is our own menu opening. A fake watcher or portal on the same bus is the same user's own program.
- **Tampering:** links and folders never pass through a shell or `xdg-open`; the link is checked again by `Link::new`, and a folder goes as a handle, so a renamed path cannot point the portal elsewhere. The power dialog is the desktop's own and the user's click decides: the one call per desktop in `power.toml` never shuts down, restarts or logs out by itself, though GNOME's dialog powers off after 60 seconds unless cancelled.
- **Information disclosure:** the tray serves only its picture, the app's id and its tooltip; the adapter logs only fault kinds, never a link, a path or a look value.
- **Denial of service:** each start and each portal call waits its bound from its table; a missing portal answers unavailable and the app runs with its look's defaults or without the open; with no watcher the item waits for one, costing one idle thread.
- **Elevation:** no `unsafe` code; the folder opens go through `rustix`'s safe calls.

### The scroll target and the clipboard (P15)
- **Spoofing:** the scroll moves the real pointer, so an app cannot tell our wheel from the user's; it never presses anything but the wheel, and not while a button is down. Any X11 client can claim the clipboard, as any program can on Windows.
- **Tampering:** this run's random token tells our own copies from others'. Another program could read it and mark its own copy with it, which only leaves that copy out of the history.
- **Information disclosure:** any program of the session can read the clipboard, as on Windows. Passwords we lend carry the password managers' hint, so KDE's Klipper and other histories leave them out; no log holds a copy, a target's bytes, a path or an app's name.
- **Denial of service:** an app that never answers costs `reply_ms` per ask on the watch's own thread and is told as busy, never a frozen keyboard. Both threads end with their handles, waiting a bounded time. On KDE Wayland an app that stalls a pipe costs `reply_ms` per piece on that route's own thread; the watch's thread ends once a read under way is done.
- **KDE on Wayland (ADR-0098):** data control lets any client of the session see and set the clipboard without the focus, as X11 does; we only use what the compositor offers every client, and our writes carry the same marks.
- **Elevation:** no `unsafe` code; the portal's one dialog now asks for the pointer beside the keyboard (ADR-0083).

### The focused box (P15, ADR-0086)
- **Spoofing:** any program of the session can claim an element has the focus or a caret that moved (ADR-0094). A caret outside the app heard last counts only when its element, asked then, says it holds the focus (`a11y/last.rs`). The worst is a wrong suggestion, as suggestions only offer words and the user's click types one.
- **Information disclosure:** AT-SPI lets any unsandboxed program of the user read other apps' text once the session's switch is on. KeyXtend turns it on with word suggestions and leaves it on, as another assistive program may use it. A box is asked for its kind before its text, and the text is never logged. A moved caret's event holds a place and no text, and only its element's app and path are looked at.
- **Denial of service:** an app that moves its caret without end is read once it rests, and each move out of focus asks one bounded state. An app that does not answer costs one bounded read on the watch's own thread; the keyboard never waits for it.
- **Elevation:** no `unsafe` code.

### The selection chips (P15, ADR-0099)
- **Spoofing:** any program of the session can claim a selection changed, that its box holds the focus, or tell false boxes. The worst is a strip in the wrong place or none; a chip only sends the keys the user clicked.
- **Information disclosure:** a look asks the kind before anything else, and reads a one-line box's first `[hidden] look` characters only to find a password's marks, dropping them at once. A password box, such marks or an app that tells half close the look with nothing more read. The selection's text is read only at Translate's click, capped, and never logged. The Paste chip asks only whether the clipboard has an owner.
- **Denial of service:** each call waits `read_ms` at most on the watch's own thread, and a late look is dropped by the shared run; the keyboard never waits for it.
- **Elevation:** no `unsafe` code.

### The mouse hook (P15, ADR-0100, ADR-0107)
- **Spoofing:** after the setup, any program of the signed-in user may make input devices, and so click and type into every app, also on Wayland, which otherwise refuses that. KeyXtend needs it to speak for the mice; the owner accepted it with the one-time password. A device named like our copy is never grabbed, which is all a spoof gains.
- **Tampering:** the rule's text is compiled in and given to the script as an argument, never read from a file another program could swap; the script runs as the administrator only through the system's own password window, by its absolute path. It is the only program the product starts outside the worker's spawner, and tidy F4 names that one file.
- **Information disclosure:** any program of the user may then read mice, never keyboards or touchpads, as the rule names neither. Nothing logs a point or a key. A mouse opened before stays readable after "Switch user", so the hook lets go of each mouse as soon as the system takes this user's right to open it away. A user in the `input` group keeps that right, and so the hook; KeyXtend never puts anyone there.
- **Denial of service:** a hook that stalls holds every mouse; the guard gives them back after `stuck_ms`, takes the copies away with what they held down and ends the run, and a crash frees them at once, as the kernel drops a dead program's grabs and copies. What follows a press the hook makes waits `press_gap_ms` at most, and the stop sends it at once. A mouse is grabbed only while nothing on it is down, so no press stays with the desktop for good.
- **Elevation:** `unsafe` only in `pointer/ioctl.rs`: the kernel's input calls, each with its buffer's size checked and a `SAFETY` comment. The setup's script also has the administrator load one kernel module, the system's own `uinput`, by a fixed path and name.

### Snip (P15, ADR-0089)
- **Spoofing:** the system's own dialogs ask for the permission and the place; a fake portal on the same bus is the same user's own program.
- **Information disclosure:** on Wayland the desktop's picture lies in a file of the user's for a moment, as the portal gives no other way; it is deleted as soon as it was read, and a failed delete is logged without its name. Neither X11 nor Wayland keeps a window of ours out of other programs' captures.
- **Denial of service:** the freeze and the dialogs wait on Snip's own jobs, never the keyboard's; a refused or late answer ends the snip with its note.
- **Elevation:** no `unsafe` code.

### The backup's places (P15, ADR-0038 decision 7)
- **Tampering:** the box is written by `kx_platform::places`' shared rules: a temp file of its own, flushed, then a rename over the box, and the folder flushed too, so a stick pulled out right after holds a whole box.
- **Denial of service:** a share that does not answer can slow the folder list alone, on the module's own thread; it is never suggested or searched.
- **Elevation:** no `unsafe` code.

### Voice typing's hosts and the away watch (P15, ADR-0101)
- **Spoofing:** only logind may own its name on the system bus, so no program of the user can send a false lock or unlock; its policy there is the system's.
- **Tampering:** a models folder is made with its owner's rights alone (0700), and one that is there already is checked by the shared rules. A model counts only by its SHA-256.
- **Denial of service:** a watch that cannot start, as when logind answers late at login, is logged and tried again as each dictation opens the microphone; a dictation's own limits (`record_max_s`, `silence_stop_s`) still end it.
- **Elevation:** no `unsafe` code. The speech itself runs in the worker (`keyxtend-worker.md`), never here.

### The sounds and the microphone check (P15, ADR-0103)
- **Spoofing:** any program of the user can stand in for the sound service, by the variable or the socket; it would hear our clicks and tones, which say only that a key was pressed, as the speakers do.
- **Tampering:** the service may refuse, close or hang at any step; the sound is dropped and the next play builds the stream afresh. A false answer to the microphone check only refuses a dictation, or lets ALSA tell.
- **Information disclosure:** the app sends its own clips, its name and the "event" role, and the user's PulseAudio cookie as every sound program does. It never records: the check lists the sources' names and opens none.
- **Denial of service:** each wait ends within `sound.toml`'s bound on the speaker's own thread, so a hung service costs its sounds, never a key; the first fault alone is logged, with its code. A connection's end shuts its socket, so no check leaves one behind at the service, which takes only so many.
- **Elevation:** no `unsafe` code, and no C library enters the app.

## Findings
### Must fix (blocks Definition of Done)
None.
### Should fix (tracked issue)
None.
### Accepted (with reason)
- The ports still absent on Linux (the see-through backdrop, the Esc watch, the list of open apps) answer "not on this system" and do nothing; each real one gets its rows here with its hands-on check.
- The away watch holds no sleep inhibitor, so a PC that sleeps at once may do so just before the dictation's sound is wiped; it is wiped as the PC wakes, and memory alone holds it unless the PC hibernates.
- If the keyring locks between the guard's check and its new item, the service may show its own prompt, which `oo7` follows; the guard asks for none.
- The keyring item's label is English in every language, as the keyring shows it to the user.
- X11 has no input isolation, so typed keys are readable by any client of the display; it is the system's limit, not ours to close.
- A caller's own `QT_QPA_PLATFORM` (for example `wayland`) wins over `xcb`, so our windows may not stay on top; it is logged without its value.
- X11 keeps no window out of a capture, so the shield is always refused: our windows hide for each freeze, and Snip records no video (ADR-0089).
- On Wayland the guard gives no focus back, as X11 cannot see which native window had it (ADR-0074).
- An app that hides its text without a password role, and shows marks we do not know (`a11y.toml`), would read as plain text: the marks, never the letters.
- XTest lets any X11 client inject input; KeyXtend's keys cannot be told from another program's (the system's limit).
- On GNOME the language key presses GNOME's own layout shortcut, as GNOME has no public call to pick an input source; a user who unset that shortcut keeps GNOME's indicator only.
- On Wayland no app may name another client's window, so `target_app` and `front_window` are none; per-app settings do not match there, and a multi-part fill stops at its first Tab, as it cannot check the app stayed the same.
- A folder reached through a link anywhere on its path (for example `/home` on Fedora Silverblue) is refused by Folder reveal, as on Windows (ADR-0046). Disks are told apart by their file system, so a FAT or exFAT data disk inside the PC is refused as a stick would be, and FUSE refuses `ntfs-3g` disks too; `openat2` needs Linux 5.6, and an older kernel finds the folder missing.
- The tray needs a StatusNotifierWatcher; on plain GNOME without the AppIndicator extension there is none, and the item waits unseen until one starts.
- The system's dialog that allows typing on Wayland waits for the user without limit; typing answers `Refused` until they allow it, and the adapter shows no notice of its own (ADR-0075's notice is the app's).
