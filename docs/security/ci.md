# Security note: CI and supply chain

- **Owner:** product owner
- **Last review:** 2026-12-24 (P14: the release workflow, ADR-0120, and its first review)
- **Status:** Reviewed

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| `contents: read` (workflow token) | Checkout the repo and read metadata. | The workflow cannot fetch the code to build. |
| No other permissions, no secrets, in every workflow but the release's | They never write to the repo or call an authenticated API. | Nothing; this is the point. |
| Release, job `check`: `actions: read` | Asks whether CI's own run passed for the tagged commit. | A release could start from a commit that failed. |
| Release, job `attest`, on a tag only: `id-token: write`, `attestations: write` | Signs the proof of origin as this workflow and stores it. | Nobody could tell our files from others'. |
| Release, job `draft`, on a tag only: `contents: write`, `attestations: read` | Checks the proof of each file, deletes an older draft of the same tag and makes the new one. | A person would carry the files by hand. |
| `persist-credentials: false` on every checkout | Keeps the token out of the checked-out `.git` config. | A later step could read or push with the leftover token. |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| Repo source and commit metadata | Public | GitHub Actions runner (ephemeral) | In transit (TLS) | Deleted when the job ends |
| `GITHUB_TOKEN` | Secret | GitHub-managed, per run | Yes | Expires at job end |
| Release files, on their way between jobs | Public | GitHub's artifacts of the run | In transit (TLS) | 90 days for a release, 3 for a trial |
| The proof of origin | Public | GitHub's attestation store and Sigstore's public log | Signed | For good, even without a published release |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| Pull-request code and events | Fork PRs run with a read-only token and no secrets; SHAs pass through `env:`, never inline in `run:` | Standard GitHub Actions job timeout | No |
| Dependabot PRs | Same as any pull request; commits are exempt from the DCO check | Standard GitHub Actions job timeout | No |
| crates.io (via `cargo`) | `cargo deny check` and `--locked` pin sources and versions | N/A | No |
| RustSec advisory DB (via `cargo audit`) | Signed, versioned advisory database | N/A | No |
| `cargo metadata` JSON and `git log` output (read by `xtask`) | Parsed into typed values; every error is reported, never a panic | N/A (developer tool) | Property tests only |
| Qt binaries (`.github/actions/qt`, Windows, Linux and macOS jobs) | aqtinstall checks each archive's SHA-256 against Qt's own server; the version comes from the stage settings, and `cargo xtask stage` refuses any other | Cached per Qt version and runner OS | No |
| aqtinstall and its Python packages (pip, at run time) | aqtinstall is pinned to the reviewed commit and py7zr to one version; the rest resolve from PyPI at run time (Accepted below). This is for the jobs that ship nothing; a release has its own row below. py7zr is `==1.1.3`, not upstream's `==1.1.0` Bad7zFile workaround, since that commit asks `py7zr>=1.1.3`; the action's setup-python `>=3.14.0` is a floor (the dev venv is 3.13) | N/A | No |
| Ubuntu packages (apt, the Linux jobs) | Ubuntu's signed archive; the Qt action names each one (`linux-packages`), and the stage's container first adds git, curl and the certificates | N/A | No |
| Container images (Ubuntu 22.04, Debian 12, Fedora 43, Arch; Docker's official ones) | Each is pinned by its digest, so the same bytes run each time; Dependabot does not move them, so a person does | N/A | No |
| Debian, Fedora and Arch packages (the start checks) | Each distribution's signed archive, at its newest state; `start.sh`, `lib.sh` and `command.sh` in `packaging/linux/ci` list them. The one command's check gets our own files from the same machine, over HTTPS by a certificate it makes for that run | 30 minutes a job | No |
| rustup (`.github/actions/rustup`, the stage's container) | The version is pinned and its installer checked by its SHA-256 before it runs | N/A | No |
| The Linux stage and its `.deb`, handed from their job to the start checks | GitHub's artifact of the same run, which checks its own digest; only the start checks read it | Kept 3 days | No |
| A release's Python packages (`.github/actions/qt`, `fresh`) | Each of the 26 has one version and the SHA-256 of its built files (`requirements.txt`, `--require-hashes --only-binary :all:`); aqtinstall is one commit, built with those alone (`--no-index`), and Python one version from GitHub's own builds. PyPI's own list knew no fault of any on 2026-12-24, and the release skill has it read again before each release. Python's set-up also fetches the newest pip, which nothing here uses: the packages go into an environment with the pip Python brings itself | No cache | No |
| GitHub's machines (a release, CI's two stages and the installer's round) | Each is named by its version (`windows-2022`, `ubuntu-26.04`), and a test refuses `-latest`. In a container, Python goes into an empty folder of the container's own, so it is the one for that Linux; the test refuses GitHub's shared folders, whose paths its runner turns into the machine's | As new as the image of the day | Unit tests |
| The pushed tag (its name, its commit) | Passed only through `env:`; `cargo xtask release tag` takes this version's tag alone, and `gate.sh` a commit on `main` whose CI run passed | 30 minutes a job | Unit tests |
| Release files from the jobs that made them | `join.sh` holds each to the fingerprint its job told as an output, and refuses a changed, missing, added or linked file and two of one name | Kept 90 days | Tests on Linux |
| Answers of GitHub's API (`gh`, in `gate.sh` and `draft.sh`) | Compared as whole words; a failed call ends the job | 30 minutes a job | Tests on Linux |
| macOS runner tools (macOS job) | Nothing is installed beyond Qt: the image's Xcode compiler and CMake build the worker's processor engine from the crate `--locked` pins, and only the test commands set `DYLD_FRAMEWORK_PATH`, to the installed Qt's own folder | Standard GitHub Actions job timeout | No |

## Threats (STRIDE-lite)
- **Spoofing:** a hijacked action tag. Mitigation: every action is pinned to a full commit SHA, and Dependabot opens the update PRs.
- **Tampering:** a malicious crate. Mitigation: `deny.toml` allow-lists licences and sources, `cargo audit` checks advisories, and builds run with `--locked`. Dependabot waits 7 days before proposing a new release.
  - cargo-deny 0.20.2 and cargo-audit 0.22.2 come pinned by version through the SHA-pinned install-action.
- **Tampering:** a tampered Qt download or Python package. Mitigation: hash checks against Qt's server, pinned aqtinstall and py7zr, and check jobs that hold no secret and publish nothing.
- **Tampering (release):** a poisoned cache or package. Mitigation: a release restores no cache, Qt and its Python packages come fresh and pinned, and a test refuses a step of the release that takes a cache.
  - What GitHub's machines bring themselves (Visual Studio, Ubuntu's signed packages) is not pinned; the stage's check and the round on each system look at the result only.
- **Tampering (release):** a file swapped between two jobs. Mitigation: fingerprints travel as job outputs, apart from the files, and each later job compares them again. The draft's files are compared once more with what GitHub says it took.
  - The draft just made is known by its number, as the tag's only one. With none or several the job stops and deletes nothing.
- **Tampering (release):** a moved tag, or one on a commit beside `main`. Mitigation: the gate stops a mistake, and the drafting job asks again where the tag is.
  - The gate does not stop a person who may push tags. GitHub takes the workflow and the gate from the tagged commit itself, so a commit beside `main` can bring a changed gate, and its files would carry a true proof of origin.
  - Only a ruleset on who may create, move or delete a `v*` tag stops that. There is none for tags today (Should fix).
- **Tampering (release):** an old draft that a person publishes while a new run replaces it. Mitigation: each draft is asked again right before its deletion. GitHub takes no condition with a deletion, so a moment stays, and the release skill says to publish nothing while a run goes.
- **Spoofing (release):** a file that says it is ours. Mitigation: `gh attestation verify` tells the workflow, the commit and the tag, and the drafting job asks it for each file first; `SHA256SUMS` alone proves only that a download is whole.
- **Elevation (release):** a stolen token. Mitigation: the jobs that build or run anything hold a token that can only read. The two that may write run on a tag only, run GitHub's own actions and our short scripts, and build nothing. The token ends with the job, and no release is public before a person publishes it.
- **Logging / repudiation:** an unsigned commit on `main`. Mitigation: the `dco` job plus a branch ruleset block the merge.
- **Information disclosure:** a pushed secret. Mitigation: GitHub push protection blocks the push before it lands, and the workflow token cannot read other repos or org secrets.
  - The Windows job builds the release app, whose manifest asks for no uiAccess (ADR-0108), and uploads nothing (`cargo xtask stage`).
  - The Linux stage and its `.deb` are uploaded for the start checks. They are a test build, no release, and the stage's own check refuses a file that names the machine that built it.
- **Denial of service:** a burst of pushes queues many runs. Mitigation: a new push cancels the superseded pull-request run; the Qt Quick step stops after `QUICK_MINUTES` (ci.yml), and the rest at GitHub's standard timeout.
- **Elevation:** a job in a container runs as root there. Mitigation: the container holds only the checkout and the same read-only token, and the program under test runs as an ordinary account (`nobody`). The start checks' containers also get `SYS_PTRACE`, so root sees which program that account runs, as on a PC; it reaches no process outside the container.
- **Elevation:** template injection through `${{ }}` inside a `run:` step. Mitigation: untrusted values are passed only through `env:`, never interpolated into `run:`.

## Findings
### Must fix (blocks Definition of Done)
None.

### Should fix (tracked issue)
Add a workflow linter (actionlint or zizmor) to CI later.

Before the first tag, the owner turns on two settings of the repository, which no workflow can: a ruleset that lets nobody else create, move or delete a `v*` tag, and immutable releases, which lock a release's files once it is published.

### Accepted (with reason)
The release's machines stay the same until a person moves them, in all three workflows at once. Do so when GitHub tells the end of one (the announcements of `actions/runner-images`), or when Qt is built with another Visual Studio, whose terms `THIRD_PARTY.md` must hold first. The pull request's trial then proves the new one.

Dependabot commits are exempt from the DCO check, because they are bot-authored and reviewed through their PR.

The DCO exemption matches the commit author *name*, so it could be spoofed. This is accepted while ADR-0030 bars outside code, because the product owner reviews every PR.

The `xtask` parsers are not fuzzed. They are developer tools that never ship, so property tests that prove they never panic are enough.

aqtinstall's own dependencies (requests, beautifulsoup4 and others) are not pinned. The Windows, Linux and macOS jobs that run it hold only the read-only token and ship nothing. A bad release on a `push: main` run could still poison the Qt and cargo caches that later runs restore, which is why the release workflow restores none and pins them all by hash (ADR-0120).

Two builds of one commit may differ in their bytes, as nobody has compared them. The proof says where a file was built, not that anyone can build the same one.
