# Security note: kx-platform-macos

- **Owner:** product owner
- **Last review:** 2026-12-18 (Qt told to leave the front alone, from the code); 2026-12-17 (P15, the macOS adapter, from the code; a friend's Mac check after P14 is still to come)
- **Status:** Draft
- **Scope:** `crates/kx-platform-macos`: the macOS adapter's clock, folders and `ships.toml`, typing, the input sources, the shortcuts, the window level, the screens, the menu-bar icon, the look, links and folders, the power dialog, the key guard, the focused box, the clipboard, and the disks and backup places. The one running copy, the calendar, the word packs and the worker's start are in `kx-platform-unix.md`; every other port is `kx_platform::absent`, covered in `kx-platform.md`.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| None | The adapter grants no capability; the kernel checks each module's own. | N/A |
| macOS's Accessibility permission (the user's own choice, asked at start) | Core Graphics posts key events only for a program the user allows | Nothing types: each key answers `Refused` with nothing sent, and every box reads as unknown |
| macOS's Automation permission for its login window (asked by macOS at the first use) | The power dialog is asked for by an Apple event | The Power key says the dialog did not open |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The program's path and the per-user folder (`Library/Application Support` in `HOME`) | Sensitive (paths hold the account name) | Memory, in `AppDirs`; `DirsError` names no path | N/A | The session |
| The modules macOS offers (`ships.toml`) | Public | Compiled into the program | No | Built in |
| Typed text and its plan (`MacInjector`) | Secret (what the user types) | Memory, for one call, as `Redacted` in the plan; the system copies it into its event | N/A | One call |
| The input sources: ids, names, languages and key characters (`Layouts`) | Public | Memory, kept until a source changes | N/A | The run |
| The bundle name, window number and process id of the app in front (`front`) | Sensitive (which apps run) | Memory; the last process id is kept to give the front back | N/A | One call; the run. Never logged, never a title |
| The wrap key (`MacKeyGuard`) | Secret | One item of the login keychain; in memory on the heap, wiped when dropped | By macOS, under the user's login | Until the user deletes the item |
| A box's role, its kind and at most `read_chars` units before its caret (`MacFieldWatch`) | Secret (what the user writes) | Memory, for one read, as `Redacted`; never logged | N/A | One read |
| The clipboard's contents, read or written (`MacClipboard`, `MacClipboardWriter`) | Secret (anything the user copies) | Memory only, as `Redacted`; what the history keeps is the module's, and the pasteboard keeps a write of ours itself | N/A | One read; a write until another copy |
| The app a copy came from (`front`) | Sensitive (which apps run) | Memory, as an `AppRef` whose `Debug` hides it | N/A | What the history keeps is the module's |
| The disks' names and the cloud folders' names (`MacPlaces`) | Sensitive (an account folder bears an address) | Memory, for one ask; never logged or printed | N/A | One ask |
| The screens, the pointer's place and the system look | Public | Memory, for one call | N/A | One call |
| A link or a folder to open (`MacWebLink`, `MacReveal`) | Sensitive (a path holds the account name) | Memory, for one call; handed to the system's workspace alone | N/A | One call |
| The app's login item (`MacSignIn`, ADR-0110) | Public (the system names the app itself) | The system's own list, changed by the first start ever, then only by the person's click | N/A | Until turned off |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| `HOME` from the environment | Only an absolute path is used; anything else fails to start | One read at start | No: pure rule, unit-tested |
| The running program's path | Must name a folder | One read at start | No |
| `ships.toml` and the other tables | Compiled in; the shared parser refuses an unknown or repeated module id, any other key and a table without the core | Built in | No: unit-tested |
| The input sources and their key data (Text Input Sources, `UCKeyTranslate`) | Read on the main thread; a source with no key data is left out, and each key gives at most the buffer's length | A caller on another thread waits `wait_ms` from `mainloop.toml` | No: unit-tested over tables |
| The window list (`CGWindowListCopyWindowInfo`) | Only the layer, the owner and the number are read; a missing value skips the window | One list per call | No |
| Clicks on the menu-bar icon, and the system's notices | Only our own class's methods answer; a notice's contents are not read | One call at a time on the main thread | No |
| What other apps tell of their boxes (accessibility elements), and that a caret moved (ADR-0094), which carries nothing | Only a known text role that can be written, with no password mark, is read, and one that does not answer is unknown and asked again a few times (`looks.toml`); a range must be a range and a text a string | Each call waits the run's `read_ms`; a read takes `read_chars` at most | No: the rule is `kx_platform::field`'s, unit-tested |
| Copies from any app (`MacClipboard`): the types and their bytes | A copy with one of `clip.toml`'s marks is left unread; a file must be a file URL, and rich text and pictures go raw to the module, which decodes pictures in the worker | The history's own cap over all parts, checked after each type; nothing past it is read. A slow app holds our clipboard thread alone | No: unit-tested rules, and tests on a Mac with pasteboards of their own |
| The keychain's item | Exactly one key long, else refused | Each ask waits `wait_ms` from `keyguard.toml` | No: unit-tested |
| The names in `/Volumes` and in the cloud apps' folder | One plain name each (`one_name`); each disk is told from the system's own list, which touches none, so a lost network disk holds no one up; the shared places rules cap lists and reads | The shared `places.toml` | No: unit-tested |
| A link to open | `Link` is checked by the shared rule (https, the allowed sites); one the system cannot read is refused | One call | No: shared rule unit-tested |
| The login item's status (`SMAppService`) | Only its four known numbers are read; any other is a refusal the row tells | One call to the system | No: unit-tested |

## Threats (STRIDE-lite)
- **Spoofing:** the adapter talks to no other process but the system's own services; `kx-platform-unix.md` covers a later copy's commands.
- **Tampering:** a changed environment variable moves the per-user folder; it is the user's own account. A program the user allowed in Accessibility can also post keys and read windows, as macOS intends.
- **Logging / repudiation:** one fixed text says the permission is missing; no text, key, app name, window or path is logged.
- **Information disclosure:** paths and typed text stay in memory; the app makes its data folder owner-only as it creates it (`kx_platform::owned`).
- **The clipboard:** any program can read it, as on Windows. A password we lend carries nspasteboard.org's marks, so clipboard tools leave it out, and it is kept off the user's other Apple devices.
- **Denial of service:** a busy main thread costs a caller `wait_ms`; a missing home folder stops the start with an error, never a panic.
- **Elevation:** no new privileges beyond the Accessibility permission. Each `unsafe` block has its `SAFETY` note and sits in the file that calls that system framework: `ax/ears`, `ax/element`, `caps`, `front`, `guard`, `inject/mac`, `keyguard/chain`, `layouts/tis`, `look`, `places/host`, `power`, `signin/service`, `tray` and `volumes`. A focus notice carries no pointer of ours, so one that comes late reaches nothing freed, and each watch ends on the main thread, never while macOS is inside its notice.

## Findings
### Must fix (blocks Definition of Done)
None.
### Should fix (tracked issue)
None.
### Accepted (with reason)
- The guard calls one method Apple does not document, `_setPreventsActivation:`, so a click never brings our app forward; it is asked for first, and left out where a macOS lacks it.
- The keychain trusts a program by its signature: a build signed by another identity, or by none, cannot read what an earlier one kept, and the stores then keep memory alone. P14 signs every Mac release with one identity (ADR-0087).
- The pasteboard is used from our own threads, one at a time, while Qt uses it on the main thread for text copied in our own Settings; reading on the main thread would let a slow app freeze the keyboard (ADR-0090).
- A program that copies our signature's identity is macOS' own matter; another program of the user's is asked about by macOS before it reads our item.
