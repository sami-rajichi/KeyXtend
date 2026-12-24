# kx-platform-unix

What the Linux and macOS adapters share (P15), so one tested copy serves both.

## What it provides

| Part | Port | What it does |
|---|---|---|
| `instance::UnixInstance` | `kx_platform::ui::Instance` | One running copy: a lock file and a socket in the user's runtime folder (`instance.toml`). A later copy's command is heard only from this user, and the running copy answers it with a byte (ADR-0118). A copy that never answered, or stuck after Quit, is ended only when it is ours. |
| `calendar::UnixCalendar` | `kx_module_api::ports::Calendar` | The local time and the zone's offset through `localtime_r`. |
| `worker::UnixSpawner` | `kx_platform::worker::Spawner` | Starts `keyxtend-worker` beside the app (ADR-0085, `worker.toml`) with two pipes, a short list of variables and no other file of ours. On Linux it can gain no right and its memory is capped; macOS has neither limit. |
| `packs::UnixWordPacks` | `kx_module_api::ports::WordPacks` | Each language's word pack mapped read-only; the folder order and the size rules are `kx_platform::packs`'. |
| `keyguard` | none | What both key guards share: a random wrap key that seals each data key, the fault each refusal means, the one worker thread whose callers wait a bounded time, and the spare key file an adapter may keep (ADR-0097). |
| `folder` | none | Files in a folder of this user's, opened relative to its handle and never through a link. Wayland's restore token uses it too. |

The worker's tests over real processes are a program of their own (`tests/worker.rs`), as a starting process briefly holds the files the tester has open.

## Rules

- **Each system's own calls sit in `instance/peer/`.** Linux holds a process by pidfd, reads its program from `/proc` and a sender by `SO_PEERCRED`; macOS hears its end on a kernel queue, asks `libproc` and `getpeereid`.
- The tables, the socket's commands and the folder rule are pure and tested everywhere; the rest is tested on both systems over real sockets.
- Each `unsafe` block carries its `SAFETY` note; `docs/security/kx-platform-unix.md` lists them.
