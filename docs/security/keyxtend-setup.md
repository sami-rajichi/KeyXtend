# Security note: keyxtend-setup

- **Owner:** product owner
- **Last review:** 2026-12-21 (P14 task 14 `kx-security-check`: every line against the code)
- **Status:** Reviewed; one real run on the owner's PC waits for the owner's yes
- **Scope:** the installer's helper (ADR-0108 decision 5, ADR-0115): `apps/keyxtend-setup`, and the rules and Windows calls it runs, kx-platform-windows' `sign` module, `sign.toml` and `dll::system_only`. The switch it uses is `uiaccess::switch` (ADR-0108 decision 4).

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| Administrator rights, asked by its manifest (`requireAdministrator`), never uiAccess | Only an administrator may add to the PC's trusted list and replace a file in Program Files | Full powers cannot be given; the program stays the simple way |
| Write to `LocalMachine\Root` | Windows gives uiAccess only to a program whose certificate the PC trusts | The same |
| Write in its own folder below Program Files | The signed copy takes the program's place there | The same |

- The helper opens no network, starts no program and writes no log file. It reads no setting, no environment value and no file but the program beside it.

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The signing key | Secret | Memory only: made without a name, so Windows stores nothing | N/A | Destroyed right after the signature and on every way out (`the_key_ends_right_after_the_signature_whether_it_worked_or_not`) |
| The certificate | Public | `LocalMachine\Root`, marked with the table's friendly name | No | Until `--remove`, or the next `--sign` |
| The program and its signed copy | Public | Its folder below Program Files; the copy as `keyxtend.exe.signing` until it takes the program's place | No | The copy: this run |

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| Its arguments | Exactly one of the table's two switches; anything else ends with `usage` before any other step (`only_one_known_switch_from_an_administrator_in_program_files_runs`) | One argument | No |
| Its own path | The folder Windows started it from, links followed once; it must lie strictly below one of Windows' Program Files folders, and the run uses that real folder (`the_run_works_in_the_real_folder_never_through_the_link_it_was_started_by`) | N/A | Unit tests of `inside`, with `..` and letter case |
| The program beside it | Read once, held open to write and delete, sharing only reading; the switch takes only our own manifest, unsigned, pinned, not asking yet (ADR-0108) | `[files] most_bytes` (1 GiB) | The switch's property tests (kx-platform-windows) |
| `sign.toml` | Compiled in; an unknown line, a short key, a switch word or file name that is not plain, no read limit, or codes that repeat or take the reserved 1 or 101 are refused, and the helper then ends with 1 | N/A | `the_shipped_table_reads_and_serves`, and eleven broken tables refused (`a_table_that_cannot_serve_is_refused`) |

## Threats (STRIDE-lite)
- **Spoofing:** removal takes only certificates whose mark and whole profile are ours; a look-alike with our subject but other powers, or another mark, stays (`a_list_holds_ours_by_its_mark_and_profile_and_a_removal_takes_only_those`). The check after signing needs the signer to be this run's certificate, byte for byte.
- **Tampering:**
  - *A swapped program between copy and sign:* the copy is created new (never over a file), held alone with no sharing, and signed, checked and moved through that one handle (`the_copy_is_held_alone_and_goes_unless_it_takes_the_programs_place`).
  - *A file changed after signing:* one changed byte fails Windows' own check (`a_byte_changed_after_signing_breaks_the_signature`), so Windows refuses it uiAccess.
  - *A false new-version file:* the helper signs only the program in its own Program Files folder, which only an administrator can change, and only if it carries our exact manifest, unsigned and not asking yet. A leftover copy is deleted before a new one is made.
  - *A planted library beside the helper:* it imports at start only KnownDLLs, `ntdll` and API sets, which Windows takes from System32 alone; its first act limits later loads to System32, and the rest are delay-loaded. A copy among files named as every library it imports and as the C runtime's still starts (`a_library_planted_beside_the_helper_never_loads`), while the same plant stops a program that takes the runtime from its folder, with the loader's own code. The delay-loaded libraries are first called only after the administrator and Program Files checks, so in a folder a user can write they never load at all; inside Program Files, after `system_only`, the delay-load helper's own call finds only System32's (`after_system_only_the_programs_own_folder_lends_no_library`). The stage refuses a helper that imports anything else at start (`only_system_libraries_load_before_the_helper_pins_system32` for the built one).
- **Logging / repudiation:** one fixed line per fault, with Windows' code and no path; a stop prints nothing more (its panic hook is silent). The exit code tells the installer what happened.
- **Information disclosure:** the key cannot be exported (`the_key_cannot_be_read_out_and_has_the_tables_size`) and lives only in memory; nothing personal is read or written.
- **Denial of service:** a running program is refused before any change (`a_running_or_missing_program_is_refused_before_any_change`, `a_running_program_is_not_read`). Any failure takes back the copy and the certificate this run added (`any_failure_after_the_first_change_leaves_the_simple_program_and_nothing_of_the_run`), so the simple program keeps working; so does an antivirus that removes the helper.
- **Elevation:**
  - *A certificate with wider powers:* code signing only, no authority, digital signatures only, the last two critical (`a_new_certificate_signs_programs_only_and_lasts_as_set`); it cannot issue other certificates or sign anything but code.
  - *A key left behind:* none is ever stored, and the run's own is destroyed after the one signature, so no other program can be signed with the trusted certificate later.
  - The helper runs only below Program Files, as an administrator, and never with uiAccess (`the_helper_asks_for_an_administrator_and_never_for_ui_access`); the stage refuses one whose manifest asks otherwise (`a_helper_that_asks_for_ui_access_or_for_no_administrator_is_refused`).

## Findings
### Must fix (blocks Definition of Done)
- None open.
### Should fix (tracked issue)
- None open.
### Accepted (with reason)
- **No time stamp:** a time stamp needs the network; the certificate lasts 100 years instead.
- **A power cut during a run** can leave the copy and a trusted certificate; the program still starts, and the next run or `--remove` takes both away.
- **Tests never touch the PC's own list:** they use a list in memory and copies in a temporary folder; one real run on the owner's PC, with the owner's yes, checks the rest.
