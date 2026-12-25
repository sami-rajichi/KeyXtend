# Security note: kx-mod-news

- **Owner:** product owner
- **Last review:** 2026-12-20 (P14 task 6 `kx-security-check`: every line against the code)
- **Status:** Reviewed
- **Scope:** the new-version look (ADR-0111): `crates/kx-mod-news` (the actor on its `kx-news` thread and its short `kx-news-look` threads), inside the uiAccess `keyxtend` process. The read itself is the worker's `news` job (`keyxtend-worker.md`), over the frames of `kx-ipc.md` and the rules of `kx-platform-net.md`.

## Capabilities
| Capability | Why needed | What breaks without it |
|---|---|---|
| `Network` | It gates `NewsKey`, one read of the table's one address. The voice module holds it too (ADR-0042, ADR-0047). | The module does not start: no question, no look. |
| `OpenLink` | It gates `WebLinkKey`, which opens the table's download page at a click on the banner's button. The selection and voice modules hold it too. | The module does not start. |

- A capability opens every port behind it, so `Network` would also open cloud speech and the model files. The module gets only the ports its manifest's `requires` names, but it writes that list itself: a test on the manifests (`the_news_module_holds_the_network_and_the_link_and_asks_for_one_look`) and review keep it to its one look.
- `LookNow`, `Looking`, `Notice` and `NoticeAnswered` need no capability (`the_events_it_hears_and_sends_need_no_capability`).

## Data handled
| Data | Class (Secret/Sensitive/Public) | Stored where | Encrypted | Retention |
|---|---|---|---|---|
| The answer (`[news] look`) | Public | The settings file | No | Until changed |
| When the last look read the page (`looked_at`) | Public | The settings file | No | Until the next look |
| The PC's IP address | Sensitive: the page's host sees it, as with any web page | Nowhere on this PC; the question says it is seen | N/A | The host's own |
| The newest version's three numbers | Public | Memory and one banner | TLS in transit | This run |

Nothing else is sent: the request is a plain GET of the fixed address with the agent `KeyXtend`, no cookie, no version, no system and no id (`a_good_file_tells_its_version_from_one_plain_get`; `kx-platform-net.md`).

## Inputs from outside (files, IPC, OS callbacks, clipboard, network)
| Input | Validation | Size/time limit | Fuzzed |
|---|---|---|---|
| The page's file | Read only in the worker: from the address's own host over checked TLS, then a JSON object whose `version` is exactly three plain numbers of 16 bits. Any other name in it is dropped | `max_bytes` (1024) in `news.toml`, by the head and by the bytes; `wait_s` a wait | Property tests of the version parser and the frames (`kx-ipc`) |
| The job's reply | `kx-ipc`: its own two kinds, fixed lengths, a fault from a fixed list | The frame's fixed size; a deadline from `wait_s`; `job_mb` | Property tests in `kx-ipc` |
| `[news]` in the settings file | Each number within its range, `look` one of three words; a bad value goes back to its default, so a broken answer asks again and never turns into a yes (`a_bad_answer_comes_back_as_a_question_never_as_a_yes`) | Ranges in `settings.rs` | No |
| `news.toml` | Compiled in; both addresses HTTPS and on one host, the size in its range, an unknown line refused | N/A | A unit test of the shipped table |
| The wall clock | It can only bring a look, never put one off past `every_days` (`no_clock_puts_a_look_off_past_its_week`) | One look in `retry_h` (`a_clock_that_jumps_ahead_and_back_costs_one_look_a_day_at_most`) | Property test |

## Threats (STRIDE-lite)
- **Spoofing:** the server is checked by TLS against the system's trusted list, and a redirect to another host is refused before it is asked (`only_the_asks_own_host_may_answer`).
- **Tampering:** whoever controls the page can only name a wrong number or none. The banner shows parsed numbers, never the file's text (`a_newer_version_shows_one_banner_that_names_its_numbers_alone`), and the button's page is compiled in, so it cannot be moved. Nothing is downloaded, opened or run by itself.
  - A settings file changed by another program can switch the look on or off or move its date; it cannot name an address.
- **Logging / repudiation:** one line a look with its kind or a fixed reason, never an address or what the file said (`each_look_logs_one_line_of_its_kind_and_nothing_it_read`).
- **Information disclosure:** before a yes nothing is read (`a_first_start_asks_once_and_looks_at_nothing_however_long_it_waits`); a no stops it, also during a look. A weekly read tells GitHub that this IP address runs KeyXtend; the question says what GitHub sees.
- **Denial of service:** a slow or endless page holds one short thread and one capped job, which its deadline ends; the actor, the stop and Quit never wait on it (`a_held_look_holds_neither_the_actor_nor_the_stop_and_tells_nothing_after_it`). No look comes due within `retry_h` of the last try, over the module's restarts too (`a_restart_of_the_module_tries_no_sooner_than_a_day_after_the_last_try`). One start runs one look at a time. A restart, as a change in Settings makes, leaves the running look to its deadline, and another can run beside it: most often the restart itself looks again for a press not answered yet (`a_press_is_answered_once_though_settings_restarts_the_module_meanwhile`), else a Yes or a new press does. Each such restart is a click too, so one click starts one job at most.
- **Elevation:** the keyboard process still holds no network code (`cargo tree -p keyxtend`); the crate forbids `unsafe`. The job has lowered rights, as every worker job, and tidy keeps the microphone, the screen and the engine out of its files.

## Findings
### Must fix (blocks Definition of Done)
- None open.
### Should fix (tracked issue)
- None open.
### Accepted (with reason)
- The file is not signed: a false number only sends the user to the fixed page (ADR-0111, Alternatives).
- `Network` is one gate for three ports. The kernel does not stop a holder that adds another of them to its own manifest; the test above and review do, and the module is first-party code.
- Someone who blocks the page keeps the user from hearing of a new version. The weekly look stays quiet, as it cannot tell this from being offline; Look now says the page could not be read.
