# kx-platform-macos

The macOS adapter (P15). It holds the foundation only: the app starts on macOS with the core modules, and each other port arrives with its own hands-on check.

## What it provides

| Part | Port | What it does |
|---|---|---|
| `MacPlatform` | `kx_platform::Platform` | The shared `kx_platform::PlainPlatform`: the monotonic clock (`kx_platform::SteadyClock`) and the folders. |
| `open` | `kx_platform::AppDirs` | `exe_dir` is the running program's folder; `user_dir` is `APP_DIR_NAME` inside `Library/Application Support` in `HOME`, as `dirs.toml` names it. It fails with `kx_platform::DirsError`, which keeps the cause. |
| `ships` | `kx_platform::ships::Ships` | The modules macOS offers, read from `src/ships.toml`: the layouts and the keyboard for now. |

Every other port answers through `kx_platform::absent`, which the app's `os/macos.rs` names one line each.

## Rules

- Plain Rust with no `unsafe` and no external crate, so it builds and tests on Windows and Linux too. The app takes it on macOS only.
- A module joins `ships.toml` only after its macOS port passes a hands-on check.
