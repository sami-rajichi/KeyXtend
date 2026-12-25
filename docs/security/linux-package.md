# Security note: the Linux package

- **Owner:** product owner
- **Last review:** 2026-12-22 (P14 task 20, against the code and the installs in Ubuntu 22.04, Debian 12 and Debian 13)
- **Status:** Reviewed; the owner's install by hand on a real desktop is still to come
- **Scope:** the `.deb` that `cargo xtask dist deb` makes (`xtask/src/dist/deb`), its two scripts in `packaging/linux/deb`, the two steps they share with the one command in `unrule.sh` and `ends.sh`, and its check in `packaging/linux/ci/deb.sh` (ADR-0112). The mouse rule's own reasons are in ADR-0100 and `kx-platform-linux.md`.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| `postinst` as the administrator, on `configure` only: it loads `uinput`, then udev reads its rules again and acts on mice and `uinput` | The mouse rule counts at once | Right-click hold and Grab wait for the next restart |
| `postrm` as the administrator, on `remove` only: the same step, then, last, `setfacl -b` on `/dev/uinput` and each mouse the rule marked, unless another rule still gives the right | The rights the rule gave end with the package, not at the next restart | A person's programs keep reading mice until then |
| `postrm` ends each process whose program lay in `/opt/keyxtend` and is gone | A removed KeyXtend must not stay on the screen, and it goes last | A copy with no files behind it stays until the sign-out |
| `postrm` makes an empty `/opt` when it is gone | The package manager takes that folder of the system's with the last package in it | The system would lack a folder it had |
| A udev rule in `/usr/lib/udev/rules.d` | Mice and `/dev/uinput` open to the signed-in person, never keyboards or touchpads | The app asks for the password itself (ADR-0100) |
| A link in `/etc/xdg/autostart` | The start at sign-in for everyone (ADR-0110) | A person who types only with KeyXtend cannot start it |

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| Each person's KeyXtend data | Sensitive | Never read, named or deleted by the package | As the app keeps it | Kept after a removal and a purge |
| The maker's name and GitHub's no-reply address | Public | The control fields | No | In every package |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| The scripts' first argument, from the package manager | Compared whole with one word; any other does nothing | N/A | No |
| `/proc/<id>/exe`, a link the kernel writes | Only a program inside `/opt/keyxtend` whose file is gone matches; one still there is another's. A container's own KeyXtend matches only after an update inside that container | One read each | No |
| The stage, for `dist deb` | Its own check runs again, its list must hold every file, and the program's stamp must be the workspace's version | The stage's budget | Unit tests of the stamp reader |
| The templates and texts, for `dist deb` | A name without a value, a language without texts, two things at one place or a folder off its root stops it; texts in the XML file are escaped | N/A | Unit tests |
| `dpkg-deb` and `git` | Found by the building account's own search path | N/A | No |

## Threats (STRIDE-lite)
- **Spoofing:** the package is not signed, as a single `.deb` seldom is; the website and the release give its fingerprint (tasks 21 and 24). The person's password goes to the system's own window alone.
- **Tampering:** every file belongs to the administrator with plain rights (755 and 644), whoever built it; none runs with another's rights, so a person cannot change the program others start. The scripts take no name, path or setting from a person, and no link they follow lies in a folder a person writes to.
- **Logging / repudiation:** the package manager's own log names the install, update and removal; the scripts print one line only when a step fails.
- **Information disclosure:** nothing is sent. The program starts under each person's own account.
- **Denial of service:** a step that fails never stops an install or a removal, and the wait for udev ends after 10 seconds. An update asks for no `change` event, so X.org keeps each mouse. An update ends no running copy, and a removal ends it last, as a person may have no other keyboard.
- **Elevation:** the scripts start only the shell's own words, `modprobe`, `udevadm`, `setfacl`, `grep`, `sed`, `mkdir`, `readlink` and `kill`, by the path the package manager sets. Any program of the signed-in person may open mice and make input devices while the package is installed, as ADR-0100 accepts.

## Findings
### Must fix (blocks Definition of Done)
None.

### Should fix (tracked issue)
None.

### Accepted (with reason)
- A rule the app's own setup wrote in `/etc/udev/rules.d` before the package came stays after a removal: it belongs to the PC's administrator, and a KeyXtend in a folder may still use it. It also hides the package's rule of the same name, which today holds the same lines.
- Without `setfacl`, the mouse's rights go at the next restart. Ubuntu's and Debian's own desktop tasks bring it; a desktop put together by hand may not.
- After a removal, a sign-in before the next restart gives the signed-in person `/dev/uinput` back, never a mouse. At a restart udev writes down which devices a sign-in may open, and nothing but the next restart takes a line of that away. Seen on Ubuntu 22.04 and 24.04, when the PC had restarted with the package; not on Debian 13.
- On Ubuntu 22.04 the rights come back when something asks udev about those devices again after the removal, as another package's install may. Its udev (249) never forgets that a device once had them. They go for good when the device is plugged in again or the PC restarts; a sign-in alone gives back no mouse. Newer systems forget at the first event (seen on 255 and 257).
- A removal clears every added right on `/dev/uinput` and the marked mice, unless another rule still gives the person the device at a `bind` event. A right that an administrator set by hand, or a rule for `add` or `change` events alone, comes back only when the device is plugged in again or the PC restarts.
- Each install, update and removal, and the app's own setup, asks udev about each mouse by a `bind` event, and udev then writes all it knows of that mouse anew. So what a rule for `add` or `change` events alone said of it, such as that the desktop should ignore it, is forgotten until it is plugged in again or the PC restarts, and a desktop started in between may use that mouse. A `change` event would have a rule for `change` speak again, but it ends a drag on X11.
- Where `/opt` itself is a link, `dpkg` takes the link with the last package that lies in it, as it does for any package, and the script then makes an empty folder. What lies behind the link stays there; the administrator makes the link again.
