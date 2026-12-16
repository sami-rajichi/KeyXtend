# Security note: kx-platform-linux

- **Owner:** product owner
- **Last review:** 2026-12-16 (P15, the GNOME fixes, from the code)
- **Status:** Draft
- **Scope:** `crates/kx-platform-linux`: the Linux adapter's clock, folders, `ships.toml`, one running copy, memory, calendar, disk room and key guard, the session read, Qt's X11 platform, the X11 window guard and screens, X11 typing, layouts and shortcuts, Wayland typing through the RemoteDesktop portal and EIS, the tray, the system look, and links and folders through the OpenURI portal (P15). Every other port is `kx_platform::absent`, covered in `kx-platform.md`.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The adapter grants no capability; the kernel checks each module's own. | N/A |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The program's path and the per-user folder (`XDG_DATA_HOME` when it is an absolute path, else `.local/share` in `HOME`) | Sensitive (paths hold the account name) | Memory, in `AppDirs`; `DirsError` names no path | N/A | The session |
| The modules Linux offers (`ships.toml`) | Public | Compiled into the program | No | Built in |
| The wrap key that seals each sealed store's data key (`LinuxKeyGuard`) | Secret | One item in the user's login keyring through the Secret Service; its label, attributes and collection alias are in `keyguard.toml`. In memory only as `Zeroizing` while a key is wrapped or unwrapped | By the keyring | Until the user deletes the item; the store's key file then stays unreadable (`Refused`), never replaced |
| A wrapped data key | Secret, sealed | Each store's `sealed.key`, as on Windows | XChaCha20-Poly1305 under the wrap key, bound to `aad` | As the store |
| The one-copy lock, socket and ending mark (`LinuxInstance`) | Public (a process id) | `$XDG_RUNTIME_DIR/KeyXtend/`, a folder of mode 0700; each file 0600 | No | The run; the next copy that takes the lock removes a crashed copy's socket and mark |
| The local time offset, a folder's mount point and free bytes | Sensitive (a mount point can hold the account name) | Memory, for one call | N/A | One call |
| The session kind and desktop (`Session`) | Public | Memory, on `LinuxPlatform` | N/A | The run |
| Other windows' ids, process ids, machine names, types and states; the active window | Sensitive (which apps run) | Memory: the guard keeps only its own windows and the last typable one's id | N/A | The run; never logged, never a title |
| Monitor rects, work area and `Xft.dpi` | Public | Memory, for one call | N/A | One call |
| Typed text, its press plan and a borrowed keycode's character (`X11Injector`) | Secret (what the user types) | Memory, for one call; `Op`, `Sym` and the plans print no key or character in `Debug` | N/A | One call; the borrowed keycode is given back at the end, or by the undo after a cut |
| Each layout's XKB names and compiled keys (`LinuxLayouts`), the home folder's path for the file manager (`LinuxShortcuts`) | Public; the path is Sensitive (it holds the account name) | Memory: the keymaps kept by their names; the path for one call, sent only to the session bus's file manager | N/A | The run; one call |
| The RemoteDesktop portal's restore token (`WaylandInput`) | Secret (it reopens the keyboard session without asking) | The data folder's `wayland-token` (`wayland.toml`), mode 0600, opened through the folder's handle, never through a link; in memory as `Redacted` | No | Until the next start, which replaces it, as each token is single use; a refused or missing token removes the file |
| Typed text and its press plan on Wayland (`EisInjector`), and the compositor's keymap and modifiers | Secret (what the user types); the keymap is Public | Memory, for one call; the keymap while the compositor's keyboard device lives | N/A | One call; the device's life |
| The tray's picture and tooltip (`LinuxTray`) | Public | Memory, on the `kx-tray` thread; served to any client of the session bus as the StatusNotifierItem's properties | N/A | While the icon lives |
| The system look: dark or light, the accent colour, reduced motion and the locale variables (`LinuxLook`) | Public | Memory, for one read or on the `kx-look` thread | N/A | One read; the watch's life |
| A link to open, or a folder's path held as an `O_PATH` handle (`LinuxWebLink`, `LinuxReveal`, `LinuxFolderReveal`) | Sensitive (a path holds the account name) | Memory, for one call; sent only to the session bus's OpenURI portal, the folder as a handle, never as text | N/A | One call |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| `XDG_DATA_HOME` and `HOME` from the environment | Only an absolute path is used; anything else falls back or fails to start | One read at start | No: pure rule, unit-tested |
| The running program's path | Must name a folder | One read at start | No |
| `ships.toml` | Compiled in; the shared parser refuses an unknown or repeated module id and any other key | Built in | No: unit-tested |
| A later copy's command on `commands.sock` | The peer's user id (`SO_PEERCRED`) must be ours, else it is refused and logged without values; one whole word from `instance.toml`, anything else ignored | One byte past the longest word, in one read that `read_ms` bounds in all, however slowly it comes | No: proptest over the decoder |
| `XDG_RUNTIME_DIR` | Only an absolute path, else a plain error and an unchecked run. It must be ours with no group or other write bit, and the app's folder a real folder of ours with no group or other bits, both checked through handles; the lock and ending mark are opened relative to that handle, never through a link. Else the copy runs unchecked and hears no one | One read at start | No: unit-tested rule |
| The ending mark (`ending.pid`) | Digits alone; that process is ended only when it is not this one and runs our own program as our user, checked after a pidfd holds it | 11 bytes | No: unit-tested parse |
| `/proc/self/mountinfo` | Kernel text; a line that does not read gives no name | Small, kernel-made | No: fixtures and proptest |
| `XDG_SESSION_TYPE`, `WAYLAND_DISPLAY`, `DISPLAY`, `XDG_CURRENT_DESKTOP` (names in `session.toml`) | Compared only; no display gives a plain error and the app ends | One read at start | No: table-driven tests |
| The caller's `QT_QPA_PLATFORM` | A non-empty value is kept, with a warning that holds no value; else `xcb` from `qt.toml` | One read before Qt starts | No: unit-tested rule |
| X server replies and the root's `PropertyNotify` events (`x11rb`) | Typed by `x11rb`; a property of another format reads as missing | `read_longs` per property; raises bounded by `LiftCap`; a broken connection is replaced at the next call | No: pure plans and orders, proptest; Xvfb tests |
| Secret Service replies (`oo7`) | From the session's own bus, which `DBUS_SESSION_BUS_ADDRESS` names and zbus follows even to a `tcp:` address; D-Bus types checked by `oo7`; a secret that is not exactly one key long is skipped; only an unlocked collection is read, so no prompt is asked for | One connection a run on the guard's own thread; a caller waits `wait_ms` at most, and after an unavailable answer later calls fail at once | No |
| The root's `_XKB_RULES_NAMES`, the XKB state and the core keyboard mapping (`x11rb`) | Names split on NUL and `,`; a layout or variant outside `name_chars` from `layouts.toml` refuses the names, rules or a model outside it read as empty, and an option outside it and `option_mark` is dropped; xkbcommon compiles only names, never a keymap file from the server | One property read and one mapping read per call | No: unit-tested parsers |
| KDE's `kxkbrc` in `XDG_CONFIG_HOME` (absolute) or `HOME/.config` | Read only when `Use=true`; a layout or variant outside `name_chars` is skipped at its place | `max_bytes` from `layouts.toml` | No: unit-tested parser |
| GNOME's input sources from the XDG settings portal, and KWin's `setLayout` answer (`zbus`) | D-Bus types checked by zbus; sources other than `xkb`, and names outside `name_chars`, are skipped | `timeout_ms` from `layouts.toml` per call; the list is kept `list_ms`, and after the first answer the portal is asked again on its own thread (`kx-layouts`), so a key press never waits on it | No: unit-tested routing over fakes |
| `/proc/<pid>/exe` of the window in front (`_NET_WM_PID`) | Only its file name is kept, for the `key_apps` setting | One link read per call | No |
| The `wayland-token` file | Read only when the data folder is ours with no group or other write bit and the file is ours alone (no group or other bits), both checked through handles; one word of `chars`, else no token is sent | `max_bytes` from `wayland.toml` | No: unit-tested rules, symlink and mode tests |
| RemoteDesktop portal replies (`ashpd`) and the EIS socket it hands over | D-Bus types checked by zbus; an interface below `version`, a refusal, a missing portal or a late step turns Wayland typing off for the run, logged once by kind | Each call, and the session and device steps that answer at once, wait `wait_ms`; the user's answer to the system's dialog has no limit, on its own thread (`kx-wayland`), while typing answers `Refused` with nothing sent; the last handle going ends that wait and the thread | No: unit-tested bounds |
| Calls to our StatusNotifierItem (`zbus`) from any client of the session bus | Only our item path and the names in `tray.toml` answer; a click's arguments must read as two `i32`, else nothing is told; other calls get `UnknownMethod` | One call at a time on the `kx-tray` thread; the icon's show waits `wait_ms` at most | No: unit-tested call mapping; live tests of a malformed click |
| The watcher's `NameOwnerChanged` (`zbus`) | Only the watcher's own name, matched by the bus; a new owner gets the item registered, at first start or again, with no answer awaited | One signal per restart | No: unit-tested rule |
| The settings portal's `ReadAll` and `SettingChanged` (`zbus`) | Only the `org.freedesktop.appearance` keys in `look.toml` are read; a value of another type, or an accent outside 0 to 1, reads as unset | `read` runs on its own thread and the caller waits `wait_ms` at most, as does the watch's start; no look is told before a `ReadAll` answered; each signal is one small value | No: unit-tested mapping |
| `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG` (names in `look.toml`) | The first name, cut at `.` or `@`, with `_` turned into `-`; only ASCII letters, digits and `-` are kept, and `C` and `POSIX` are skipped | One read per look | No: unit-tested rule |
| The OpenURI portal's answer (`zbus`) | A missing portal or method reads as unavailable, any other D-Bus error as refused; the portal's own dialog is the system's | Each call waits `wait_ms` | No: unit-tested mapping |
| A folder to show (`LinuxReveal`, `LinuxFolderReveal`) | Absolute only; Reveal opens it through links. Folder reveal checks each part from the root is a real folder (`kx_platform::folder`), opens it with `openat2` and `RESOLVE_NO_SYMLINKS`, so no part can have turned into a link since, and refuses it when `fstatfs` names a disk `open.toml` lists (network, FUSE, FAT, exFAT, optical). Both hand the portal an `O_PATH` handle without `O_NOFOLLOW` | One open per call | No: shared rule unit-tested; symlink, flag and fake-portal tests |
| EIS events (`reis`): seats, devices, the keyboard's XKB keymap and its modifiers and group | Typed by reis; only an XKB keymap of at most `max_keymap` bytes is read, from offset 0 without mapping it, and compiled by xkbcommon with no environment names and no include paths, so it can name no file; a keymap that does not compile gives no keyboard | The handshake and each write wait `wait_ms`; a write that cannot finish shuts the socket and drops the keyboard; the thread watches its end beside the socket | No: unit-tested keymap and state rules |

## Threats (STRIDE-lite)
- **Spoofing:** the clock, folders and ships table talk to no other process; the ports below say what each one reaches.
- **Tampering:** a changed environment variable moves the per-user folder; it is the user's own account, as on Windows' known folder.
- **Logging / repudiation:** the adapter logs only fixed texts and fault kinds, never a path, a title, a window id, a key or typed text.
- **Information disclosure:** paths stay in memory and never reach an error message or log.
- **Denial of service:** a missing home folder stops the start with an error, never a panic.
- **Elevation:** no new privileges; the `unsafe` blocks are listed per port below.

### The one copy, memory, calendar, disk room and key guard (P15)
- **Spoofing:** another user cannot reach the socket in the 0700 folder, and `SO_PEERCRED` refuses one that could. A process of the same user can send Show or Quit, as any program in the session can post the command on Windows.
- **Tampering:** a same-user process can write a false ending mark; the end only hits a process that runs our own program as us and is not this one, as Windows' ending window allows.
- **Information disclosure:** nothing secret is logged; the guard logs only its fault's kind. While the keyring is unlocked, any unsandboxed program of the same user can read the wrap key, as any of them can unwrap DPAPI data on Windows.
- **Denial of service:** a copy that connects and stays silent or sends slowly costs `read_ms` once per connection. No Secret Service, no login collection, a locked one or one slower than `wait_ms` gives `Unavailable` for the run, never a prompt, so each sealed store keeps memory alone with its notice.
- **Elevation:** three `unsafe` blocks, each with its `SAFETY` note: two in `calendar.rs` (`localtime_r` and reading the time it filled) and `malloc_trim` in `memory.rs`; every other system call goes through `rustix`'s safe calls.

### The session, Qt's platform, the window guard and the screens (X11, P15)
- **Spoofing:** X11 lets any client of the display read every key press and the screen, and send fake input, so any X11 program on the same display can read what KeyXtend types there. Wayland apps are kept apart; X11 cannot be.
- **Tampering:** any client can restack our windows or change their properties; the guard writes back what is missing and lifts them again, bounded by `LiftCap`.
- **Information disclosure:** the guard reads other windows' ids, process ids, types and states, never their titles or contents; logs never hold typed text, a title or a window id.
- **Tampering, unmanaged windows (ADR-0080):** X11 keeps them over every managed window, so one that stayed shown would cover a system dialog; each hides with its feature and a press outside the keyboard still reaches the app under it.
- **Denial of service:** a client that keeps covering our windows costs at most `LiftCap`'s raises before a pause, and a full-screen window or a notice, which lie above our layer, is never fought; a missing window manager falls back to direct stacking and the whole monitor.
- **Elevation:** no `unsafe` code; the app sets Qt's platform through kx-ui's one environment setter before it starts any other thread, and the guard's watch and pause threads (`kx-x11-guard`, `kx-x11-resume`) start later.

### Typing, layouts and shortcuts (X11, P15)
- **Spoofing:** XTest lets any client of the display send fake keys, so the keys KeyXtend sends look like any other program's; X11 has no way to mark them as ours.
- **Tampering:** a character outside the keymap borrows the highest empty keycode for one press, and a same-display client could change it in that time. Every plan ends by giving the keycode back, and a cut plan runs its undo, which lets go of held keys and gives the keycode back.
- **Information disclosure:** any X11 client can read the keys we send and the borrowed keysym, as it can read the physical keyboard. The adapter never logs a key, a character, an id or the home path.
- **Denial of service:** each D-Bus call waits its table's bound (`bus_timeout_ms` for shortcuts), and the file manager's call asks for no answer, so a slow start never blocks the keyboard; a missing portal, KWin or file manager reads as nothing there. Super tapped alone waits on a thread of its own for the click to end, `limit_ms` at most, then is dropped.
- **Elevation:** no `unsafe` code; xkbcommon's FFI sits inside the `xkbcommon` crate. The system monitor is one of `shortcuts.toml`'s absolute paths, with no argument and no text of the user's, started by the user's own systemd, so it runs with the session's rights and environment and none of ours.

### Typing, layouts and shortcuts (Wayland, P15)
- **Spoofing:** the system asks the user in its own dialog before any key goes out, and only the compositor sees our EIS keys, from a device of their own. The restore token lets a later start skip that dialog, so it is kept owner-only and never logged.
- **Tampering:** a same-user process can replace or remove the token file; the worst is a new dialog, or a token the portal refuses, which also asks again. A file not ours alone, or one reached through a link, is not read.
- **Information disclosure:** Wayland apps cannot read the keys we send. The adapter logs only fixed texts and fault kinds, never the token, a key or a character; reis prints every EIS message, keys included, to standard error when the `REIS_DEBUG` variable is set, as any same-user process that sets our environment could also read our memory.
- **Denial of service:** each portal call and step that answers at once, the handshake and each write wait their bounds from `wayland.toml`. A write the compositor does not take in time shuts the EIS socket, so the compositor removes our device and lets go of any key it held, such as Ctrl or Shift; typing answers `Refused` until the next start. A refusal, a missing portal or a late step leaves typing off for the run, logged once, and the `kx-wayland` thread ends when the last handle goes.
- **Elevation:** no `unsafe` code; the EIS client is pure Rust and the socket's system calls go through `rustix`.

### The tray, the system look, links and folders (P15)
- **Spoofing:** any client of the session bus can call our item's `Activate` or `ContextMenu`, as any program can post a click to the tray on Windows; the worst is our own menu opening. A fake watcher or portal on the same bus is the same user's own program.
- **Tampering:** links and folders never pass through a shell or `xdg-open`; the link is checked again by `Link::new`, and a folder goes as a handle, so a renamed path cannot point the portal elsewhere.
- **Information disclosure:** the tray serves only its picture, the app's id and its tooltip; the adapter logs only fault kinds, never a link, a path or a look value.
- **Denial of service:** each start and each portal call waits its bound from its table; a missing portal answers unavailable and the app runs with its look's defaults or without the open; with no watcher the item waits for one, costing one idle thread.
- **Elevation:** no `unsafe` code; the folder opens go through `rustix`'s safe calls.

## Findings
### Must fix (blocks Definition of Done)
None.
### Should fix (tracked issue)
None.
### Accepted (with reason)
- Every other port is absent, so only the core modules run; each real port gets its own row here with its hands-on check.
- The runtime folder is per user, not per session, so a second graphical session of the same user reaches the first one's copy.
- If the keyring locks between the guard's check and its new item, the service may show its own prompt, which `oo7` follows; the guard asks for none.
- The keyring item's label is English in every language, as the keyring shows it to the user.
- X11 has no input isolation, so typed keys are readable by any client of the display; it is the system's limit, not ours to close.
- A caller's own `QT_QPA_PLATFORM` (for example `wayland`) wins over `xcb`, so our windows may not stay on top; it is logged without its value.
- On X11 the scroll layer, the page marks, the low layer and the shield refuse with `NOT_BUILT`, as those modules do not ship on Linux.
- On Wayland the guard gives no focus back, as X11 cannot see which native window had it (ADR-0074).
- XTest lets any X11 client inject input; KeyXtend's keys cannot be told from another program's (the system's limit).
- On GNOME the language key presses GNOME's own layout shortcut, as GNOME has no public call to pick an input source; a user who unset that shortcut keeps GNOME's indicator only.
- On Wayland no app may name another client's window, so `target_app` and `front_window` are none; per-app settings do not match there, and a multi-part fill stops at its first Tab, as it cannot check the app stayed the same.
- A folder reached through a link anywhere on its path (for example `/home` on Fedora Silverblue) is refused by Folder reveal, as on Windows (ADR-0046). Disks are told apart by their file system, so a FAT or exFAT data disk inside the PC is refused as a stick would be, and FUSE refuses `ntfs-3g` disks too; `openat2` needs Linux 5.6, and an older kernel finds the folder missing.
- The tray needs a StatusNotifierWatcher; on plain GNOME without the AppIndicator extension there is none, and the item waits unseen until one starts.
- The system's dialog that allows typing on Wayland waits for the user without limit; typing answers `Refused` until they allow it, and the adapter shows no notice of its own (ADR-0075's notice is the app's).
