# kx-platform-macos

The macOS adapter (P15), over Apple's own frameworks through the `objc2` bindings. Nothing ships until a hands-on check on a real Mac.

## What it provides

| Part | Port | What it does |
|---|---|---|
| `MacPlatform` | `kx_platform::Platform` | The shared `kx_platform::PlainPlatform`: the monotonic clock and the folders. |
| `open()` | `kx_platform::AppDirs` | `exe_dir` is the running program's folder; `user_dir` is `APP_DIR_NAME` inside `Library/Application Support` in `HOME` (`dirs.toml`). |
| `ships` | `kx_platform::ships::Ships` | The modules macOS offers (`ships.toml`): the layouts and the keyboard for now. |
| `inject::MacInjector` | `InputInjector` | Key events and Unicode text posted with Core Graphics, each with the modifier flags held at that moment. It needs the user's Accessibility permission, asked at start. |
| `layouts::source` | `LayoutSource` | The input sources turned on, the one in front, each one's characters (`UCKeyTranslate`), and the switch to another. |
| `shortcuts::MacShortcuts` | `Shortcuts` | Apple's own shortcuts from `shortcuts.toml`; Finder and Activity Monitor are opened, not typed. |
| `guard::MacGuard` | `WindowGuard` | Our panels lie in Apple's level for assistive tools and never bring our app forward. |
| `screens::MacScreens` | `Screens` | Each screen's room in points, without the menu bar and the Dock, and the pointer. |
| `tray::MacTray` | `Tray` | The menu-bar icon; a click opens our own menu. |
| `look::MacLook` | `SystemLook` | Dark mode, the accent, reduced motion and the display language, heard again at each change. |
| `open::{MacWebLink, MacReveal}` | `WebLink`, `Reveal` | Links in the user's browser and folders in Finder, through the workspace. |

The one running copy and the calendar are `kx-platform-unix`'s, shared with Linux.

Every other port answers through `kx_platform::absent`, which the app's `os/macos.rs` names one line each.

## Rules

- **Tables and plans are pure.** Key codes, keymaps, typing plans, shortcuts and screen sums build and are tested on every system; only the files that call Apple's frameworks are macOS-only.
- **AppKit and the input sources answer on the main thread alone.** `mainloop` runs a call there at once, or queues it and waits a bounded time.
- **Points are the core's pixels.** Every screen counts as 100 %, as macOS places windows in points whatever the screen's scale.
- A module joins `ships.toml` only after its macOS port passes a hands-on check.
