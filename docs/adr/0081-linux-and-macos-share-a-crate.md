# 81. Linux and macOS share a crate

- **Date:** 2026-12-16
- **Status:** Accepted (2026-12-16), with P15's macOS adapter.

## Context

- The one running copy (a lock file and a Unix socket) and the local calendar were written and tested for Linux. macOS needs both, and only four calls differ: who sent a command, and how another process is held, checked and ended.
- The owner wants one solution for every system, and no logic twice. Until now no platform adapter could depend on another crate named `kx-platform-*` (tidy D2).

## Decision

1. **`kx-platform-unix` holds what the two adapters share.** Each system's own calls sit in small files of their own inside it.
2. **The app takes it on Linux and macOS**, beside the system's adapter.
3. **Tidy D2 lets a platform adapter depend on the crates `platform_shared` names**, and no one else but the app and the test tools.

## Consequences

- One tested copy serves both systems, and its tests run over real sockets on both CI machines.
- The adapters still never depend on each other.

## Alternatives

- **In `kx-platform`:** it is the ports crate and holds no `unsafe` code or system calls; refused.
- **A copy in `kx-platform-macos`:** the same logic twice; refused.
