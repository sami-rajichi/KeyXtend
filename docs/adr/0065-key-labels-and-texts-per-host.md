# 65. Key labels and texts per host

- **Date:** 2026-11-28
- **Status:** Accepted (2026-11-28), from the P13 design the owner approved. Amended as built (2026-12-05). Builds on ADR-0031: what its per-platform tables do for shortcuts, per-host keys now do for the bottom row's names and the texts; macOS and Linux adapters stay in P15.

## Context

- The owner wants one design for every platform, so a port to another system reworks no module (2026-10-16, 2026-10-23, again 2026-11-28).
- ADR-0031 made shortcuts per platform, but the bottom row still names Windows' keys: the `win` key shows our drawing of the Windows logo (`icons.toml [keys]`), and the texts call it Win and the Windows key.
- Some user texts name Windows where a neutral word works, such as the notice that Windows refused the mouse watcher.
- `Host` already names the kernel-side trait in `kx-module-api/src/cx.rs`.
- Apple and the Linux distributions guard their logos, and Apple keyboards print ⌘ on the command key.

## Decision

Decided with the owner on 2026-11-28; the design is [`2026-11-28-settings-design.md`](../superpowers/specs/2026-11-28-settings-design.md) (Every platform).

1. **`HostOs`.** A host value (Windows, macOS, Linux) in `kx-module-api`, set once by the app, picks the key-label and text variants. Tests can set any host on any system.
2. **The bottom row per host.** Only its labels and the system key's icon change per host, never the board's ids, order or roles:
   - Windows: Ctrl · Alt · the Windows logo;
   - macOS: control · option · ⌘ command;
   - Linux: Ctrl · Alt · Super.
3. **Where the names live.** A per-host name is a translation key ending in `-windows`, `-macos` or `-linux`, read before the plain key (ADR-0017), and the system key's icon is a theme token per host (`icons.toml [system_key]`), picked by `HostOs::key_icon`. One lookup order in `kx-module-api` serves `kx-ui` and the gates. These are labels and drawings, not OS mappings, so no adapter table holds them; the adapters' tables keep the shortcuts (ADR-0031).
4. **No vendor logo.** No Apple or distribution logo is drawn on any key.
5. **Neutral texts.** User texts say "the system", never an operating system, where a neutral word works ("Follow the system"). An operating system's name appears only in a per-host key.
6. **Tidy F6.** A `cargo xtask tidy` rule refuses the word "Windows" in a user text (every `.ftl` file under `i18n`) outside a key with its host's suffix; the words and suffixes come from the root `Cargo.toml`, and comments are not user texts.
7. **Other host facts come from ports.** The clipboard shortcut's keys, the app ids in the real-key list and the settings folder's opener come from the platform's port; macOS and Linux fill them in P15.

## Consequences

- The keyboard and Settings read the same on every system; a P15 adapter adds table rows and texts, not module code.
- A text true on one system only, such as the hidden run's notice, becomes a per-host key; every per-host name has EN, FR and AR texts.
- F6 catches a new "Windows" in a text at review time, before it ships.
- On macOS the system key and the Shortcuts key both show the command icon; P15 settles the clash (`docs/items/P15.md`).

## Alternatives

- **`cfg!(target_os)` in each crate:** tests could check only their own system's labels, and system checks would spread into modules; refused for one value the app sets.
- **⌘⌥⌃ symbols alone on macOS (spec §3.5's first idea):** the design names the keys as words, with ⌘ on command as Apple keyboards print it; refused.
- **Apple's or a distribution's logo on the system key:** trademarks; refused.
- **Name the type `Host`:** taken by the kernel-side trait in `cx.rs`; refused for `HostOs`.
