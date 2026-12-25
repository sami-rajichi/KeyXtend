---
name: kx-new-module
description: Use when starting a new feature module (kx-mod-*) or a new platform adapter in the KeyXtend project. Creates the crate from the project template, wires it into the workspace, and sets up tests, a security note and docs so the module can be built and tested on its own.
---

# New KeyXtend module

**Before you start:**
- The roadmap phase for this module has an approved plan in `docs/superpowers/plans/`. If not, stop and use `superpowers:writing-plans` first.
- Read the module's section in the design spec, `ARCHITECTURE.md` (invariants) and `docs/adr/`.

## Steps
1. **Create** `crates/kx-mod-<name>/` with:
   - `Cargo.toml`: `version.workspace = true`, `publish = false`, `license-file.workspace = true`. Dependencies: only `kx-module-api` plus pure utility crates (`serde` for the settings). Dev-dependencies: `kx-platform-fake`, `kx-test-support`, `proptest`.
   - `src/lib.rs`: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, and a `pub struct <Name>Module` that implements `Module`.
   - `src/manifest.rs`: a `static MANIFEST: Manifest` with `id`, `version: env!("CARGO_PKG_VERSION")`, `requires`, `provides`, the **smallest** `capabilities` list that works, `settings: Some(&SPEC)`, and `essential: false` (only the ui, the keyboard and the layouts are essential: the app cannot run without them, so they never switch off).
   - `src/settings.rs`: the settings struct, and `SPEC`, a `SettingsSpec` with `version: 1`, the embedded `defaults.toml`, the `migrations` list, `validate: validate_as::<T>` (`T` is the settings struct), `page: include_str!("../settings-page.toml")` (or `""` when Settings shows no page, as `kx-mod-layouts` does), `live: false` and `offers: None`, as `kx-mod-snip/src/settings.rs` does (ADR-0063).
     - The struct derives serde with `#[serde(deny_unknown_fields)]`, implements `Settings` (`check` holds the range rules) and has **no `Default` values**.
     - `defaults.toml`, beside `Cargo.toml`, is the only place the defaults live: every setting, no `version` key.
     - `settings-page.toml`, beside it, lays out the module's Settings page: its rows, controls and ranges (ADR-0063).
   - `src/logic/`: pure state machines and algorithms. No I/O. Time comes from `Clock`.
   - `tests/`: integration tests through `kx_test_support::host::FakeHost`, with `kx-platform-fake` services. Golden files go through `kx_test_support::golden` (`assert_golden`), not `insta`.
   - `README.md`: a purpose paragraph, the services used and provided, the capabilities with a one-line reason each, and the settings.
2. **Wire it up:**
   - add it to the workspace `members`;
   - add a Cargo feature `mod-<name>` in `apps/keyxtend/Cargo.toml` (on by default only if the spec says so);
   - register the module in `picked()` in `apps/keyxtend/src/boot.rs` behind that feature.
3. **Security note:** copy `docs/security/TEMPLATE.md` to `docs/security/<name>.md` and fill in the capability table now. The threats get filled in later with `kx-security-check`.
4. **Check** that the ARCHITECTURE.md code map lists the crate; add a line if it does not.
5. **Run** `cargo xtask tidy` and `cargo test -p kx-mod-<name>`. Both must pass with the empty module.
6. **Commit:** `feat(<name>): scaffold module` with `Signed-off-by`.

## Rules
- A module never talks to the OS. If it needs something new from the OS, add a **port** (a trait) to `kx-module-api`, implement it in `kx-platform-fake` first (with tests), and only then in `kx-platform-windows`.
- UI for the module goes in `crates/kx-ui/qml/<Name>.qml` (the folder is flat), with one cxx-qt bridge object in `crates/kx-ui/src/bridges/`. Its lists are paged, 5 rows per page (ADR-0008).
