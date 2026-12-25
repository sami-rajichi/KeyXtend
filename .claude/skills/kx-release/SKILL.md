---
name: kx-release
description: Use when preparing a tagged KeyXtend release - version, tag, GitHub's draft, checks by hand, then publishing in order. Never publish without the owner's explicit yes.
---

# Release

GitHub builds every file from a version tag into a draft (`.github/workflows/release.yml`, ADR-0120). **Each push, tag, publishing and pull request needs its own yes** (AskUserQuestion).

1. **Preconditions:**
   - every module passed `kx-module-done`, and no "Must fix" is open in `docs/security/`;
   - every cloud service's facts are read again on its own pages, with a new `read` date (and terms number) in `crates/kx-mod-voice/services.toml` and `services-own.toml` (ADR-0047);
   - a file this version no longer has, such as an old engine's `ggml-*.dll`, is deleted by the installer (`stale` in `xtask/src/dist/script/entries.rs`), as an update leaves it in place otherwise;
   - `THIRD_PARTY.md` and `licenses/` are up to date, and PyPI knows no fault of the packages in `.github/actions/qt/requirements.txt`;
   - the owner turned on immutable releases and a ruleset on who may create, move or delete a `v*` tag (`docs/security/ci.md`).
2. **Version and texts,** by a pull request: the workspace version, "Unreleased" in `CHANGELOG.md` under it with the date, and `packaging/release/notes.md`.
3. **Tag:** once CI passed on `main` for that commit, push `v<version>` on it. A run can be repeated for 30 days only; after that, tag a new commit.
4. **The run** stops at any wrong tag, commit or file, and ends in a draft. Publish nothing while it goes.
   - An upload that failed leaves a part of a draft; run it again, which deletes that one first.
   - When only the draft's own script is at fault, the tag stays: take the run's files, join them with `join.sh` and the fingerprints in its log, and run the mended `draft.sh` in a checkout of the tag, with the owner's yes.
5. **Check by hand,** with the draft's files:
   - installer and portable folder on Windows (`kx-windows-manual-test`), each started and typed with from the draft's own file before anything is published; `.deb` and folder on Linux;
   - `gh attestation verify <file> --repo <owner>/<name>`, and the notes.
6. **Publish in this order,** after the owner saw the draft:
   1. the release;
   2. the website: `cargo xtask site`, then `cargo xtask release newest`, at the tag. `install.sh`, from the run's artifact `release-linux`, goes up with it, never before the release's files, at an address without a redirect. All of it, with the film as `film.mp4`, is the one commit of the branch `website`, which GitHub Pages serves. Then click each download and try the one line, at the real address;
   3. winget: the folder `kept/winget` of the artifact `release-windows`, after `winget validate`, by a pull request to `microsoft/winget-pkgs` (ADR-0109), then one real install. Once it is listed, the line "Coming soon: winget" in `README.md` and `packaging/release/notes.md` becomes the command, and `winget.on` in `[workspace.metadata.site.parts]` turns true, by a pull request; then the website goes up once more;
   4. the announcement.
7. **Never** change a published release; a fault gets a new version. No key of ours signs anything (ADR-0108).
