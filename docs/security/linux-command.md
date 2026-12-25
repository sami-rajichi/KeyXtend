# Security note: the one command for Linux

- **Owner:** product owner
- **Last review:** 2026-12-25 (P14: a download that goes on after a cut, also at a server that sends no parts, and the password before it, from the code and the real curl and wget 1.21); 2026-12-22 (P14 task 21, against the code, the installs in Fedora 43, Arch, Debian 12, Debian 13 and Ubuntu 22.04, and an update and a removal in a home on a real network disk)
- **Status:** Reviewed; nothing is published yet, so nobody has run it against the real addresses
- **Scope:** the script that the website serves (`packaging/linux/install.sh` with `turn.sh`, `fetch.sh`, `folder.sh` and `ends.sh`, their texts in `install.toml`), the line that brings it, what `cargo xtask dist linux` fills into it (`xtask/src/dist/linux`), the folder's archive, and its check `packaging/linux/ci/command.sh` (ADR-0112). The `.deb` it may install has a [note of its own](linux-package.md).

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| Runs as the person, by `sh -c` with the script's text | One line to paste, with no file to find and make runnable | A person with one finger would need several steps |
| Fetches one file over HTTPS from the project's release | The program itself | Nothing to install |
| `sudo` for `apt-get install` and `remove` of that one package | An install for everyone, with what it needs | It goes into the person's own folder instead |
| `sudo` for the mouse rule that the app's own setup wrote, at a removal | The rule and its rights would stay behind (ADR-0100) | The script prints the one command for it |
| Writes in the home: `~/.local/opt/keyxtend` and the work folder `.keyxtend` beside it, `~/.local/bin/keyxtend`, and the menu entries and icons in the data folder | The install without an administrator | No menu entry, no command |
| Ends the person's own copies at `--remove` | A removed KeyXtend must not stay on the screen; it goes last | A copy with no files behind it stays until the sign-out |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The person's KeyXtend data | Sensitive | Never read or changed; the last sentence of a removal names the folder | As the app keeps it | Kept |
| The password for `sudo` | Secret | Never seen: `sudo` asks for it on the terminal itself | N/A | None |

The script sends nothing: no version, language or name of the PC goes with the download. GitHub sees the address that asks, as for any download.

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| The script itself, from the website | The line takes only a text that starts and ends as the script does, and follows no redirect, so nothing leads to plain HTTP. All of it is functions and only its last command calls one, so half of it does nothing: a test cuts it at the end of every line and at every letter of that command | `stall_s` seconds, 30 | Every cut |
| The downloaded file | Its SHA-256 must be the one in the script before anything opens it. Never a list of sums from the network | The free space, checked first; a download that stands still for `stall_s` seconds ends; at most `tries` tries, `pause_s` seconds apart, each from where the last one stopped | A wrong file, a cut one and parts that do not fit, by curl and by both wgets |
| A redirect of the file | HTTPS only: `curl --proto '=https'`; the old wget sends plain HTTP to a port where nobody listens, the new one gets `--https-enforce=hard`. Tried with the three real programs | N/A | No |
| `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME` | Whole paths only, a home without control characters. Quoted everywhere; written into menu entries by the same rules as the app's own | N/A | Homes with spaces, quotes, `$`, `` ` ``, `\`, `%`, `*` and Arabic |
| The language variables, `TERM`, `TMPDIR` | The language picks one of three functions by whole words; the others are only compared or quoted | N/A | No |
| The first word given | One of two, compared whole; anything else stops | N/A | No |
| The work folder, its run's name, and what a stopped run left there | The name is only compared with the process's own start; an old copy goes back only while the new one is still beside it. Outside it only folders named `keyxtend.run.<process>-<start>` of a run that has ended are deleted | N/A | Every call of every program stopped or killed, then run again; names that are near stay |
| What `dpkg-query`, `getconf`, `df`, `ldd` and `/proc/<id>/exe` say | Compared or printed, never run | One read each | No |
| The workspace's tables, for `dist linux` | A value with a quote or a control character, a sentence the shell would read, an address that is not HTTPS, or a mark without a value stops the build | N/A | Unit tests |

No value from the network, a file or a variable becomes a command: the script has no `eval`, and a test keeps it so. The kept copy starts itself once more from its own text, so a disk on the network can delete it.

## Threats (STRIDE-lite)
- **Spoofing:** a person trusts the website's address and its HTTPS certificate, as with any such command. The script is not signed. Whoever controls the website controls what the command does; the page is GitHub's, behind the owner's account.
- **Tampering:** the website serves the script and the release serves the files, so a file swapped in one place is caught by the sum from the other. Parts of a cut download are held to the same sum as a whole one; when they do not fit they are thrown away, and the file comes whole once more. The files wait in a new folder that only the person can write to. A program of the same person could still change them between the check and the use; it could change anything else of theirs too.
- **Logging / repudiation:** `apt` keeps its own log. The folder's install keeps none.
- **Information disclosure:** nothing is sent. `ldd` runs the loader on our own checked files only.
- **Denial of service:** each reason to stop comes before the download, or leaves a whole copy. The new one is unpacked beside the old one, and both are on the disk (`sync`) before the first old file goes.
  - **A stop or a power cut in the swap** leaves both copies in the hidden work folder and none in its place. Until the next run nothing starts from the menu; that run puts the old copy back first, before any download.
  - **A power cut soon after an update** finds the new copy on the disk. The menu entries are written after it and are on the disk before the script says that it is done.
  - **A file that cannot be deleted,** on a home on the network or another account's, moves aside or is named at the end; no copy is lost for it.
  - **Two runs at once:** one works at most, also on what a killed run left; the other one stops with a sentence and changes nothing. A test starts two together some hundred times. An update ends no running copy.
- **Elevation:** started through `sudo` the script stops, as the home would be another's. `sudo` gets four fixed commands: `true`, which only has it ask for the password before the download, `apt-get` with one checked file or one name, and the mouse rule's removal, whose text holds no value of the person's. The folder way needs no rights and refuses to run as root, so it leaves no file of root's in a home. The script never starts KeyXtend.

## Findings
### Must fix (blocks Definition of Done)
None.

### Should fix (tracked issue)
None.

### Accepted (with reason)
- **A script run as it comes** cannot be read first by someone who only pastes it. The page can show the script under its own address, and it is written to be read.
- **After a removal, some rights on mice may come back until the next restart** on Ubuntu, as after the package's: the same step takes them, and the [package's note](linux-package.md) says what each system does.
- **The program lies where the person's other programs can change it,** as with every program in a home. The `.deb` is the safer way and is taken first where it fits.
- **Two PCs that share one home** and run the command at the same moment are not told apart, as a process's name means nothing on another PC.
- **The copy of the script in the folder can only remove:** it cannot hold the sum of the archive it lies in.
