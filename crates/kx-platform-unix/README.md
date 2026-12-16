# kx-platform-unix

What the Linux and macOS adapters share (P15), so one tested copy serves both.

## What it provides

| Part | Port | What it does |
|---|---|---|
| `instance::UnixInstance` | `kx_platform::ui::Instance` | One running copy: a lock file and a socket in the user's runtime folder (`instance.toml`). A later copy's command is heard only from this user, and a copy stuck after Quit is ended only when it is ours. |
| `calendar::UnixCalendar` | `kx_module_api::ports::Calendar` | The local time and the zone's offset through `localtime_r`. |
| `folder` | none | Files in a folder of this user's, opened relative to its handle and never through a link. Wayland's restore token uses it too. |

## Rules

- **Each system's own calls sit in `instance/peer/`.** Linux holds a process by pidfd, reads its program from `/proc` and a sender by `SO_PEERCRED`; macOS hears its end on a kernel queue, asks `libproc` and `getpeereid`.
- The tables, the socket's commands and the folder rule are pure and tested everywhere; the rest is tested on both systems over real sockets.
- Each `unsafe` block carries its `SAFETY` note; `docs/security/kx-platform-unix.md` lists them.
