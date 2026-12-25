# kx-platform-macos

The macOS adapter (P15), over Apple's own frameworks through the `objc2` bindings, and through our own declarations where they have none. Nothing ships until a hands-on check on a real Mac.

## What it provides

| Part | Port | What it does |
|---|---|---|
| `MacPlatform` | `kx_platform::Platform` | The shared `kx_platform::PlainPlatform`: the monotonic clock and the folders. |
| `open()` | `kx_platform::AppDirs` | `exe_dir` is the running program's folder; `user_dir` is `APP_DIR_NAME` inside `Library/Application Support` in `HOME` (`dirs.toml`). |
| `ships` | `kx_platform::ships::Ships` | The modules macOS offers (`ships.toml`). |
| `inject::MacInjector` | `InputInjector` | Key events and Unicode text posted with Core Graphics, each with the modifier flags held at that moment. It needs the user's Accessibility permission, asked at start. |
| `qt::qt_vars` | `kx_platform::ui::QtVars` | The variable that keeps Qt from bringing our app to the front as it starts (`qt.toml`). |
| `layouts::source` | `LayoutSource` | The input sources turned on, the one in front, each one's characters (`UCKeyTranslate`), and the switch to another. |
| `shortcuts::MacShortcuts` | `Shortcuts` | Apple's own shortcuts from `shortcuts.toml`; Finder and Activity Monitor are opened, not typed. |
| `guard::MacGuard` | `WindowGuard` | Our panels lie in Apple's level for assistive tools and never bring our app forward. |
| `screens::MacScreens` | `Screens` | Each screen's room in points, without the menu bar and the Dock, and the pointer. |
| `tray::MacTray` | `Tray` | The menu-bar icon; a click opens our own menu. |
| `task::MacTaskButton` | `TaskButton` | Settings' icon in the Dock while it is open, through the app's activation policy; it asks for no focus (P14, not seen on a Mac yet). |
| `signin::MacSignIn` | `SignIn` | The start at sign-in (ADR-0110): the app's own login item through `SMAppService`, from macOS 13 and an app bundle only. |
| `look::MacLook` | `SystemLook` | Dark mode, the accent, reduced motion and the display language, heard again at each change. |
| `power::MacPower` | `PowerDialog` | macOS' own Shut Down dialog, asked of its login window by an Apple event (`power.toml`) and answered only by the user. |
| `keyguard::MacKeyGuard` | `kx_crypto::KeyGuard` | One item of the login keychain holds the wrap key (ADR-0087, `keyguard.toml`); it never asks the user anything. |
| `field::MacFieldWatch` | `FieldWatch` | The focused box, its caret's moves (ADR-0094) and a few words before its caret, through the accessibility elements in `ax` (ADR-0088, `ax.toml`). |
| `scroll::MacScroll` | `ScrollTarget` | The pointer goes to the window last pointed at, turns the wheel and comes back (ADR-0091, `scroll.toml`). |
| `clip::{MacClipboard, MacClipboardWriter}` | `Clipboard`, `ClipboardWriter` | Copies heard through the pasteboard's change count, and written beside nspasteboard.org's marks (ADR-0090, `clip.toml`). |
| `places::MacPlaces` | `Places` | Quick-fill's backup places: the home folder, the disks in `/Volumes`, and the cloud apps' folders, one per account (`places.toml`). |
| `volumes::MacDiskRoom` | `kx_crypto::DiskRoom` | The free bytes and the mount point of a folder's disk. |
| `open::{MacWebLink, MacReveal}` | `WebLink`, `Reveal` | Links in the user's browser and folders in Finder, through the workspace. |

The one running copy, the calendar, the word packs and the worker's start are `kx-platform-unix`'s, shared with Linux.

Every other port answers through `kx_platform::absent`, which the app's `os/macos.rs` names one line each.

## Rules

- **Tables and plans are pure.** Key codes, keymaps, typing plans, shortcuts and screen sums build and are tested on every system; only the files that call Apple's frameworks are macOS-only.
- **AppKit and the input sources answer on the main thread alone.** `mainloop` runs a call there at once, or queues it and waits a bounded time.
- **Points are the core's pixels.** Every screen counts as 100 %, as macOS places windows in points whatever the screen's scale.
- **No app is asked from the main thread.** A focus notice only wakes `ax`'s listener, which looks from its own thread within the read limit; a copy is read on our own threads too, one at a time.
- A module joins `ships.toml` once every port it needs is real, so the hands-on check can try it.
