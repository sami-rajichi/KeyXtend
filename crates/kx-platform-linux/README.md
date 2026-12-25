# kx-platform-linux

The Linux adapter (P15). The app starts on Linux with the core modules; every window goes through X11 (ADR-0074), and each other port arrives with its own hands-on check.

## What it provides

| Part | Port | What it does |
|---|---|---|
| `LinuxPlatform` | `kx_platform::Platform` | The shared `kx_platform::PlainPlatform` (the monotonic clock and the folders) plus the session read at start; `new` fails with `kx_platform::DirsError`, which keeps the cause, when either folder is unknown. |
| `dirs` | `kx_platform::AppDirs` | `exe_dir` is the running program's folder; `user_dir` is `APP_DIR_NAME` inside the XDG data home `dirs.toml` names: `XDG_DATA_HOME` when it is absolute, else `.local/share` in `HOME`. |
| `ships` | `kx_platform::ships::Ships` | The modules Linux offers, read from `src/ships.toml`. |
| `session` | `Session` | X11 or Wayland and the desktop, read once from the variables `session.toml` names; no X11 display is a plain error. |
| `qt` | the app's `qt_vars` step | Qt's platform is `xcb` (`qt.toml`), unless the caller set one; the app sets it through kx-ui before it starts any other thread. |
| `x11::X11Guard` | `kx_platform::ui::WindowGuard` | Keeps our windows above, sticky, off the taskbar and unfocusable over `x11rb`; lifts them again when a window of their layer covers them; puts each in its place as it shows (ADR-0092), and again after a new scale, which it tells where Qt cannot follow it before its next start, as on KDE (`scale.rs`); notes where the pointer comes onto the keyboard, for the scroll target. |
| `x11::X11Screens` | `kx_platform::ui::Screens` | Each RandR monitor cut to the work area (Mutter's per-monitor one where published, KWin's read in the right scale), with the `Xft.dpi` scale. |
| `x11::X11TaskButton` | `kx_platform::ui::TaskButton` | Gives the Settings window the class and desktop file name `keyxtend-settings` (`x11.toml`) before it shows, so a desktop lists it as a program of its own (P14). The icon comes from Qt (`_NET_WM_ICON`). |
| `disk::LinuxDiskRoom` | `kx_crypto::DiskRoom` | A folder's free bytes through `statvfs`, and its mount point. |
| `keyguard::LinuxKeyGuard` | `kx_crypto::KeyGuard` | Data keys sealed under a wrap key kept in the Secret Service, or in a private key file while it is missing or locked (ADR-0097). |
| `memory::LinuxMemory` | `kx_platform::ui::Memory` | glibc's heap trim after a look change. |
| `crash::keep_private` | the app's `private_crashes` step | The kernel leaves our memory, and the worker's, out of a crash file (core dump). |
| `layouts::LinuxLayouts` | `kx_module_api::ports::LayoutSource` | The layouts from GNOME's input sources (settings portal), KDE's `kxkbrc` or X11's XKB names; their keys compiled by xkbcommon, a lam-alef ligature spelled as its two letters as on Windows. On X11 the one in front comes from the XKB group, and the language key asks KWin over D-Bus on KDE, else locks the XKB group. On Wayland the one in front is the desktop's own word (GNOME's most recently used source, KWin's `getLayout`), else the listed layout that types as the EIS keyboard's group; GNOME and KDE switch. |
| `inject::X11Injector` | `kx_module_api::ports::InputInjector` | Keys and text through XTest in the server's keymap; a character outside it borrows a spare keycode for one press and gives it back. X11 sessions. |
| `inject::EisInjector` | `kx_module_api::ports::InputInjector` | The same press plans as evdev codes on the portal's EIS keyboard, in the compositor's keymap; a character outside it is refused (`Unmappable`). Wayland sessions. |
| `shortcuts::LinuxShortcuts` | `kx_module_api::ports::Shortcuts` | Each desktop's shortcuts from `shortcuts.toml`, pressed by the keys of the layout in front through XTest (`new`) or EIS (`wayland`); the file manager through its D-Bus `ShowFolders`, and KDE's Emoji Selector by its shortcut's action (`invokeShortcut`). |
| `wayland::WaylandInput` | shared by the three above on Wayland | One RemoteDesktop portal session for the keyboard and the scroll's pointer (`wayland.toml`), asked at start on the `kx-wayland` thread with the restore token kept owner-only in the data folder, then the EIS keyboard (`reis`) followed until the last handle goes (ADR-0075). GNOME before 49 and KDE never say the layout or Caps Lock over EIS, so the layout source names the one and the keyboards' lights (`wayland.toml`'s `[lights]`) the other. A write the compositor does not take shuts the link, which lets go of any key held. |
| `tray::LinuxTray` | `kx_platform::ui::Tray` | A StatusNotifierItem (`tray.toml`) with the app's own picture; a click on it opens our QML menu (ADR-0019). With no watcher yet the item waits, and registers whenever one starts or restarts. |
| `look::LinuxLook` | `kx_platform::ui::SystemLook` | Dark or light, the accent and reduced motion from the settings portal's `org.freedesktop.appearance` keys (`look.toml`), followed on the `kx-look` thread; the display language from the locale variables. |
| `open::{LinuxWebLink, LinuxReveal, LinuxFolderReveal}` | `kx_module_api::ports::WebLink`, `kx_platform::ui::Reveal`, `kx_module_api::ports::FolderReveal` | Links and folders through the OpenURI portal (`open.toml`), never `xdg-open`; a folder goes as an `O_PATH` handle, so the file manager opens the folder itself. Folder reveal follows `kx_platform::folder`'s rule, shared with Windows, and refuses network, FUSE and removable disks. |
| `power::LinuxPower` | `kx_module_api::ports::PowerDialog` | GNOME's or KDE's own power dialog, asked for over D-Bus (`power.toml`) and answered only by the user; another desktop has none, so the Power key says it did not open. |
| `signin::LinuxSignIn` | `kx_platform::ui::SignIn` | The start at sign-in (ADR-0110, `signin.toml`): `keyxtend.desktop` in the person's autostart folder over the package's, each desktop's off read and never undone. |
| `scroll::LinuxScroll` | `kx_module_api::ports::ScrollTarget` | Scrolls the window the user pointed at by a trip of the pointer (ADR-0083, `scroll.toml`): `XTest` on X11, the portal's EIS pointer on Wayland. |
| `clip::{LinuxClipboard, LinuxClipboardWriter}` | `kx_module_api::ports::{Clipboard, ClipboardWriter}` | The clipboard history's watch, reads and writes over X11's `CLIPBOARD` selection on both systems (ADR-0084, `clip.toml`), on threads of their own (`kx-clip-watch`, `kx-clip-owner`). |
| `clip::{WaylandClipboard, WaylandClipboardWriter}` | `kx_module_api::ports::{Clipboard, ClipboardWriter}` | The same through Wayland's data control (`ext-data-control-v1`), picked where the compositor offers it, as KDE does (ADR-0098). |
| `field::LinuxFieldWatch` | `kx_module_api::ports::FieldWatch` | The focused box's kind, its caret's moves (ADR-0094) and the few words before its caret over the accessibility bus (ADR-0086, `a11y.toml`), under the run Windows shares. Never a password box, a terminal or a box of unknown kind. |
| `selection::LinuxSelectionWatch` | `kx_module_api::ports::SelectionWatch` | The focused box's kind, selection and line boxes over the accessibility bus (ADR-0099, `a11y.toml`), under the run Windows shares; where a Wayland app hides its place, the strip sits by the keyboard. Translate's text is read only at its click. |
| `pointer::LinuxPointerHook` | `kx_module_api::ports::PointerHook` | Each mouse grabbed through the kernel and spoken through a `uinput` copy, the engine on the `kx-mouse-hook` thread under a guard (ADR-0100, `pointer.toml`). A mouse is taken only while nothing on it is down, and let go while another user is in front (ADR-0107). A one-time udev rule, set through the system's password window, opens mice and copies, never keyboards. |
| `places::LinuxPlaces` | `kx_module_api::ports::Places` | The backup box's places (ADR-0038 decision 7, `places.toml`) under `kx_platform::places`' shared rules: the home folder, the sticks and disks in the kernel's list of mounts, and the cloud apps' own folders. A disk another machine or a program serves is only listed, never suggested or searched. |
| `snip::{LinuxDesk, PortalDialogs}` | `kx_platform::snip::{Desk, Dialogs}` | Snip's freeze (ADR-0089, `snip.toml`): the X server's pixels and the window manager's list on X11, the Screenshot portal's picture on Wayland, read by the media worker; and the FileChooser portal's Save and folder dialogs. No video yet. |

The one running copy, the calendar, the word packs and the worker's start are `kx-platform-unix`'s, shared with macOS.

Every other port answers through `kx_platform::absent`, which the app's `os` names one line each.

The X11 tests need an X server: `xvfb-run -a cargo test -p kx-platform-linux --test xvfb -- --ignored`, and `--lib x11:: -- --ignored` for the connection's own. Under WSL add `-l -s "-listen tcp -screen 0 1280x1024x24"`, as WSLg mounts the X socket folder read-only.

Under WSL the clipboard's app-name test fails over TCP, where the server knows no process. Run it in a mount namespace whose `/tmp/.X11-unix` is a fresh `tmpfs`, without those flags.

The typing tests also need `setxkbmap`: `xvfb-run -a cargo test -p kx-platform-linux --test xtype -- --ignored`, with the same WSL flags.

The tray, look, open, power, box-watch, selection, away and portal-name tests talk to stand-in services on a private bus, one at a time, as CI runs them: `dbus-run-session -- cargo test -p kx-platform-linux --lib -- --ignored --test-threads=1 listen:: tray:: look:: open:: power:: field:: selection:: away:: wayland:: snip:: bus::`.

Wayland typing needs a real GNOME or KDE Wayland session with the RemoteDesktop portal (xdg-desktop-portal 1.17 or later; xdg-desktop-portal-gnome 45 or later, or xdg-desktop-portal-kde 6.1 or later). Its pure parts, the token file and the EIS keymap are tested in the plain run.

## Rules

- Pure logic (tables, parsers, plans) builds and tests on every system; only the OS calls are Linux-only.
- Each `unsafe` block carries its `SAFETY` note; `docs/security/kx-platform-linux.md` lists them.
- A module joins `ships.toml` only after its Linux port passes a hands-on check.
