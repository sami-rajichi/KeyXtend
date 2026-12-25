# 111. The new-version look: one small file, asked first

- **Date:** 2026-12-20
- **Status:** Accepted (2026-12-20), from P14 task 6 and the release design the owner approved. Builds ADR-0004's update checks; its `update` job is named `news`, as it updates nothing.

## Context

- KeyXtend ships outside a store too, so nothing tells a person that a newer version, or a security fix, is out. A program that updates itself would download and run code beside a uiAccess keyboard.
- The design ([`2026-12-19-release-design.md`](../superpowers/specs/2026-12-19-release-design.md), New versions) asks once, looks once a week after a yes, and only tells.
- The keyboard program holds no network code (ADR-0004), and any page read tells its host the PC's IP address.

## Decision

1. **A module of its own.** `kx-mod-news` asks, plans the looks and tells; a build without its Cargo feature `mod-news`, or a ships table without `news`, has no question, no rows and no look.
2. **A worker job of its own.** `keyxtend-worker news` reads one file and answers three numbers or one fixed fault through checked `kx-ipc` frames. `cargo xtask tidy` keeps the microphone, the screen and the engine out of it. One job serves one look.
3. **One table, compiled in.** `news.toml` holds the file's address, the download page and the file's largest size. No setting holds them, so no settings file can point the look or the button elsewhere. Only the address's own host may answer: a redirect to another host is refused, and the table's test keeps both addresses on one host.
4. **What it sends.** A plain GET of that address with the agent `KeyXtend`: no version, no system, no id, no cookie. The host sees the PC's IP address, and the question says so.
5. **What it reads.** A JSON object whose `version` is exactly three plain numbers, as `{"version": "1.2.3"}`; other names are passed over. Nothing else of the file leaves the worker, so a banner can only show numbers.
6. **Asked first.** `[news] look` starts as `ask`. Each start asks once, with Yes and No; Yes saves `on` and looks at once, No saves `off`. The banner has no third button: a question left by Esc, which works while the banner has the keyboard's focus, or by quitting with it open, is not answered, and the next start asks again. So a notice's question may now end unanswered (`NoticeAsk::skip`).
7. **When it looks.** A look is due once a week is over by monotonic time or by the date, whichever says so first; a look that never was, or one dated in the future, counts as a week old.
   - Both are needed: monotonic time stands still while a Linux PC or a Mac sleeps, and the date can be wrong.
   - No single wait is longer than `check_s`, one hour by default, as the system's own wait stands still while the PC sleeps. Each wait's end reads both clocks again, which touches no network. So a PC that slept past its week looks within an hour of waking, and one that sleeps each night looks within a day after each week.
   - No look comes due sooner than `retry_h` after the last one this run tried; only a Yes and Look now do not wait. So a wild clock costs one look a day at most, and never stops the look for good.
   - On Linux and macOS that rest counts only the time awake, as monotonic time stands still in sleep. So after a failed look the next try can come some days later there, and a PC awake for less than `retry_h` a week looks once those hours are over. Accepted: the date cannot end the rest, as it may be wrong, and a start of KeyXtend tries at once.
8. **A look that reads nothing** is quiet: one log line with its kind, the saved date stays, and the next start, or the end of the rest, tries again.
9. **Newer** means greater by number than this copy. Its banner shows once per version in a run, with a button that opens the download page through `WebLink`, and Close. Equal and older say nothing.
10. **Look now** in Settings looks once whatever the switch says, as the click is its own yes, and always answers in words. It starts no weekly look and answers no question.
    - Each change of `[news]` starts the module again, so the press outlives that start, which looks again and answers; Settings writes the changes that wait before it asks.
    - The row says Looking… until the answer. While the module does not run, the row is dim and names the feature to switch on, as every button that asks a feature's module now does.
11. **Version 0.0.0 is a development build.** Every version is newer than it, so the app leaves the module out of a copy that says 0.0.0 (`keyxtend::news::offered`). A copy a store updates is left out in the same place.
12. **A hidden run** (ADR-0037) keeps the module off: it neither asks nor looks.

## Consequences

- Each release must put the new `newest.json` on the project's page, after its files are there. Until the page has the file, each look fails quietly.
- A page taken over by someone else can name a false number or none; it cannot change where the button leads, and nothing is downloaded or run.
- `Network` has a second holder beside voice, and `OpenLink` a third. A capability opens every port behind it. A module gets only the ports its manifest's `requires` names, but it writes that list itself, so nothing but a test on the manifests and review keeps the holders apart.
- A Linux or macOS ships table offers the module where its worker can start.

## Alternatives

- **GitHub's release API:** a larger reply, a rate limit shared by everyone behind one address, and a format that is not ours; refused.
- **A signed file:** the file only names a number and the button's page is fixed, so a forged one gains nothing a signature would stop; refused for 1.0.
- **Download and install the update:** code from the network beside a uiAccess keyboard; the product's spec allows a notification only; refused.
- **No question, on by default:** it would tell GitHub the PC's IP address without a yes; refused.
