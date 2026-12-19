# 76. Each platform ships only hand-tested modules

- **Date:** 2026-12-13
- **Status:** Accepted (owner, 2026-12-12, with P15's plan).

## Context

- The owner's rule for P15: only what the owner can test by hand ships; anything else stays out.
- Windows ships every module. Linux gains its ports one by one, and macOS can be built and unit-tested on GitHub's Macs but not tried by hand yet.
- Cargo features already leave a module out of a build, and its keys then show dimmed with an "off" tip.

## Decision

1. **One table per platform.** Each platform crate holds an adapter table `ships.toml` that lists the module ids it offers. `kx_platform::ships` parses it strictly: an unknown or repeated id, or any other key, fails.
2. **The app keeps only listed modules.** `picked()` starts a module only when its feature is on and the table lists it. The keys of a module left out show as in a build without that module.
3. **Joining the table.** A module joins a platform's table only after its hands-on check on that system, and only once every port it needs is real, not an absent adapter.
4. **Windows lists every module**, and a test holds that it does. A test also holds the ids equal to the app's module list.
5. **Absent adapters.** A port a platform cannot fill yet answers through a shared "not on this system" adapter (`kx_platform::absent`). Each one gives the port's honest unavailable answer and never panics.
6. **macOS builds stay unreleased** until a hands-on check on a real Mac. Its table lists the core only.

## Consequences

- Linux can merge port by port without shipping an untested feature.
- Each system's start-up names its absent ports, so what remains is visible in one file.
- Whether a left-out module's keys hide instead of dimming is for the owner to settle at the Linux hands-on check.

## Alternatives

- **Cargo features per platform:** they hide a module only at build time, and the check stays in CI scripts; refused for one table beside the adapter.
- **A runtime setting:** users could turn on untested features; refused.
