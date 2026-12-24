# Contributing

Thank you for helping! KeyXtend is a keyboard and a mouse in one, all with one click. So every change must keep it usable with the **left button alone**.

## Code contributions (for now)
We welcome [problems, ideas and test reports](https://github.com/sami-rajichi/KeyXtend/issues) about the version you downloaded. The code is all rights reserved (ADR-0030), so we merge only the owner's code; if that changes, each contributor first signs an agreement that gives the owner the rights.
Building and running the code need the owner's written permission (`LICENSE`); the steps below are for the owner's own work.

## Before you code
- Read `ARCHITECTURE.md` and the design spec in `docs/superpowers/specs/`.
- For a new feature, open an issue first. Large changes need an ADR (`docs/adr/`).

## Set up a Windows build
- Install Visual Studio 2022 Build Tools with the C++ workload (MSVC), and Rust through `rustup`; `rust-toolchain.toml` pins the toolchain.
- Install Qt 6.11.2 for MSVC 2022 64-bit (`win64_msvc2022_64`), the version `qt_version` in the root `Cargo.toml` pins; CI installs it with aqtinstall (`.github/actions/qt`).
- In each shell that builds, set `QMAKE` to Qt's `bin\qmake.exe` and put that `bin` folder first in `PATH`. Any folder works, a portable one too; nothing goes in the registry.
- For the Qt Quick tests, run `cargo test -p kx-ui --test texts` first, then `qmltestrunner` as `crates/kx-ui/qmltest/README.md` says.
- Without Qt, leave out the app and build `kx-ui` with `--no-default-features`, as one step of CI's Linux job does.

## Rules
- **Tests first.** Logic is tested without the OS, using `kx-platform-fake` and an injected clock. UI is tested with Qt Quick Test (`qmltestrunner`), finding controls by accessible name.
- The required checks are the jobs in `.github/workflows/ci.yml`; run the same commands locally before you push.
- `cargo xtask dco <base> <head>` checks every commit in that range carries a DCO sign-off.
- No `unsafe` outside `crates/kx-platform-*`, except cxx-qt bridge blocks in `kx-ui/src/bridges/` and the test tools in `tools/` (ADR-0013, ADR-0014).
- Never log typed text, clipboard data, passwords or transcripts.
- UI never needs scrolling, dragging or right-click. Lists are paged, 5 rows per page.
- KeyXtend is free, and its code is closed to copying. New dependencies must allow a closed app, sold or free: no GPL or AGPL, no part for non-commercial use only, LGPL only as a replaceable library (ADR-0030, ADR-0121, `deny.toml`). Data, fonts and models go in `THIRD_PARTY.md`.

## Commits
- Conventional Commits (`feat(scroll): …`, `fix(keyboard): …`).
- Every commit is signed off (`git commit -s`). The sign-off stays as the project's own record and CI check; it grants no open-source licence (ADR-0030).

## Testing on Windows
CI cannot test uiAccess, admin windows or real apps. Follow `.claude/skills/kx-windows-manual-test/SKILL.md` and save the report in `docs/test-reports/`.

- Build the two test tools with `cargo build -p kx-target-window -p kx-gates`.
- The gates move the real mouse and keyboard, so run them only when the owner agrees. `kx-gates` with no arguments prints its commands.
- Gates that click the Qt keyboard need uiAccess on both sides. Install the keyboard and a release `kx-gates` with `cargo xtask dev-install <folder>`, then run `kx-gates` from there.
- The installed `kx-gates` reads `kx-gates.toml`, each phase's file (`kx-gates-p3.toml` to `kx-gates-p13.toml`) beside it, else from `tools/kx-gates`. A relative path starts at its file's folder, so in copies beside the installed exe write the repo paths (`[paths] out`, `[apps.target] exe`, `[g22_bench] worker` and `weak_worker`, `[g22_product] program`) in full; `[g8] program` already points at the installed app. `[g22_bench] voice_dir` and `[g22_staged] stage` stay relative, as their checks refuse a full path and their gates run from the repo.
- This PC's models folder goes in a git-ignored `kx-gates.local.toml` beside `kx-gates.toml`, as `[g22_bench] models_dir = 'D:\your\models'`; it may set only the keys `cfgfile::LOCAL_KEYS` lists, and an installed `kx-gates` reads it only beside its exe.
- G22's cloud line also needs the owner's daily data folder in that file, as `[g22_cloud] daily_dir = 'D:\your\data'`; it borrows the sealed keys from there, and without it the line prints one skipped line.
- `kx-gates shots` takes the book's pictures and writes them into `site/pictures/shots/` and `site/shots.toml`. It runs from `cargo run --profile shots -p kx-gates -- shots`, which is optimised and without uiAccess, as Windows never starts an unsigned program that asks for it; it films the test build, which `cargo build -p keyxtend --release --features gate-input --target-dir target/gate-input` makes and which finds Qt only with Qt's `bin` folder in `PATH`; the pictures of the suggestions also need the product's word packs in a folder `words` beside it. `--plan` only says what it would take, and `--windows` only which windows show now, by class and program. Turn Do Not Disturb on first: a notice over a picture's box stops the run. `mouse-rclick-key` and other pictures without a word carry `once = true` and serve every language. A new picture is an entry in its chapter's file of scenes, `kx-gates-shots-<chapter>.toml`, never code, and a new chapter's file is one line in `cfgfile::SHOTS`; they are built into the tool, so build it again after a change. Where words decide how things lie, the tool takes their places from `crates/kx-ui/qmltest/fixtures/shown.js`, which `tst_shown.qml` measures and whose README says how to renew it. `--plan` also plays every scene on a made-up stage: its `holds` is true, or names the first picture that would not show what it must.
- `g22 keyxtend` and `g22 bench` pass the gate-only sound flag, so they run only from `cargo run -p kx-gates --features voice --`; the default build, which `dev-install` signs, holds no gate flag.
- Build their gate worker with `cargo build --release -p keyxtend-worker --features gate,card`, with `VULKAN_SDK` set for the card part, and the app with `cargo build --release -p keyxtend --features gate-voice`. `kx-gates-p11.toml` keeps both lines beside the paths they build, and the features come from `g22::WORKER_FEATURES` and `APP_FEATURES`.
- `cargo xtask stage` builds the worker with `[workspace.metadata.stage.windows.engine] features`, which hold the card part, so it needs `VULKAN_SDK` set too. Set it once in the script that readies your build shell, not per command.
- A new part that ships needs its notice: name it in `xtask/notices.toml`, or its crate needs a licence file. `cargo xtask licences` says what is missing, and the stage refuses without it.
- The stage takes the Visual C++ runtime from the newest Visual Studio 2022 on the PC, and says "For tests only" when that is older than the tools Qt was built with.
- `g22 keyxtend --device <pick>` picks the device for one run in place of `[g22_product] device`, for example `cpu` or a card's id.
