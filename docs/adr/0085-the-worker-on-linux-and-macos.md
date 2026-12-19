# 85. How the worker starts on Linux and macOS

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), with P15's plan.

## Context

- Everything that decodes pictures, opens backups or reaches the network runs in `keyxtend-worker`, started with lowered rights (ADR-0004). Windows gives it a restricted token and a job object; neither exists elsewhere.
- Tidy F4 keeps `std::process::Command` out of product code, as it inherits whatever it is not told to close.

## Decision

1. **One starter for both systems**, `kx-platform-unix`'s `UnixSpawner`, through `posix_spawn`.
2. **The worker gets** its stdin and stdout, nothing on stderr, the few variables `worker.toml` keeps and the system's own search path. Every other file of ours is closed.
3. **On Linux it can gain no right:** a short-lived thread gives up new rights (`no_new_privs`) and starts it, so the keyboard itself keeps its own. A worker that does not show it is ended before its first ask.
4. **On Linux its memory is capped** (`RLIMIT_DATA`) at its job's budget, also before the first ask.
5. **macOS has neither.** Its worker runs as the user's own program does, until a signed build can use Apple's sandbox.
6. **Linux ships the worker without the speech engine** for now, for pictures and vault backups alone.

## Consequences

- A start costs one short thread; the worker's end is heard by another, which reaps it under a lock, so a stop never reaches a stranger's process.
- The rights are the user's own less any gain. A file sandbox (Landlock) can come later without changing the starter.

## Alternatives

- **`bubblewrap` or a systemd unit:** not on every system, and one more program to trust; refused.
- **`fork` with steps before `exec`:** unsafe in a program with many threads; refused.
