# 120. The release is built by GitHub from a tag, as a draft

- **Date:** 2026-12-24
- **Status:** Accepted (2026-12-25), with v1.0.0's own run; from P14 task 26. Completes ADR-0108, ADR-0109, ADR-0111 and ADR-0112, which say what the files are.

## Context

- The programs carry no paid signature (ADR-0108), so people need another way to know that a file is ours and unchanged.
- The files come from two systems and pass through several machines. One wrong or swapped file would reach everyone.
- A build on one person's PC cannot be checked by others, and may carry that PC's names or faults.

## Decision

1. **A pushed version tag starts it,** `.github/workflows/release.yml`. The tag must be the workspace's version in three plain numbers. Its commit must be on `main`, and CI's own run for the push of that commit must have passed. Anything else stops before a build.
   - The checks' names alone could mislead: the weekly run leaves the same names, skipped, on the same commit. So the run itself is asked.
   - The gate stops mistakes, not a person who may push tags: GitHub takes the workflow and the gate from the tagged commit itself. Only a ruleset on who may create, move or delete a `v*` tag stops that.
2. **It ends in a draft.** Only a person publishes it. A second run replaces a draft of the same tag, and stops at a release that people can see.
3. **Nothing comes from a cache,** as an earlier run could have filled it. Qt comes from its own server, by Python packages pinned by their hashes in `.github/actions/qt/requirements.txt`. The builds are CI's own actions and scripts, with a switch for this.
   - Each machine is named by its version, never `-latest`, which may move between a trial and the tag. CI and the installer's round make their stages on the same ones.
   - Windows is `windows-2022`, whose Visual Studio 2022 has the C++ runtime that Qt 6.11.2 is built with (14.44).
4. **Each file is checked where it is made.** The installer goes one round, install and remove. The `.deb` and the one command run on Debian 12. No made text may name the machine that made it.
5. **Each file is held to its fingerprint from there on.** The making job tells the fingerprints as its output, not beside the files. Every later job compares them and refuses a changed, missing or added file. `SHA256SUMS` is made in one place, `packaging/release/ci/join.sh`.
6. **Rights are split.** Every job may only read. One job signs the proof of origin (`actions/attest`). One writes the draft, after it checked that proof on each file. Neither runs a program of ours. The run holds no secret but GitHub's own token.
7. **The page has what people download:** the installer, the portable zip, the `.deb`, the Linux folder, two lists of parts and `SHA256SUMS`. `install.sh` and winget's listing stay with the run for 90 days, signed as well:
   - the script holds the fingerprints of the Linux files, so it must come from another place than they do (ADR-0112);
   - the listing is for winget's own project (ADR-0109).
8. **The list of parts (SBOM) is made by `cargo xtask sbom`,** as CycloneDX 1.6, one a system. Each system holds other crates, other parts and another Qt, and its own machine knows them best.
   - It takes everything from the sources of the notices, so the two cannot disagree: the crates of each program from `cargo tree`, the parts inside Qt from Qt's own lists, the rest from `xtask/notices.toml`.
   - A program's crates stand in one flat list under it. Which crate brought which is not told.
   - Its number comes from everything else in it, and it holds no time, so the same commit and tools give the same bytes. The C++ runtime's version is the machine's own.
9. **`newest.json` is made by `cargo xtask release newest`** beside the made website. A person puts it up with the website after the release, so the app never tells of a version nobody can download (ADR-0111).
10. **A pull request that changes any of this runs a trial:** the same builds and checks at a test version, without the two jobs that may write.

## Consequences

- `gh attestation verify <file> --repo <owner>/<name>` tells anyone that a file is from this workflow and which commit it was made of. It does not prove that the source is good.
- A release takes some hours, as nothing is cached.
- What GitHub's machines bring themselves, such as Visual Studio and Ubuntu's packages, is as new as the day, not pinned.
- A tag set too early, on a commit whose CI still runs, stops at the gate. The run can be started again once CI passed.
- The proof stays public even when a draft is thrown away.
- **v1.0.0's run** built, checked and signed every file, and stopped only at the draft: the script asked for the tag by its short name, which GitHub does not find for a tag with a message of its own. The mended script then made the draft on the owner's PC, from the run's files, after the same checks of fingerprint and proof. The next tag shows the mended step on GitHub.
- `packaging/release/notes.md` is the text beside the files; its names come from the tables.

## Alternatives

- **A build on the owner's PC:** nobody else could check it; refused.
- **Publish at once:** a fault would reach people before anyone looked; refused.
- **`cargo auditable`:** it writes the crates into each program. The stage would then build in two ways, for less than the signed lists already tell; left out.
- **A ready tool for the SBOM:** those for cargo know nothing of Qt, the voice engine or the fonts; refused.
- **One list for both systems:** no single machine knows both, and a reader could not tell which part is in which file; refused.
- **`install.sh` on the release's page:** a swapped page would then change the script and the files together; refused.
