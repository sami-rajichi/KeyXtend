# 97. Linux keeps a spare wrap key in a private file

- **Date:** 2026-12-18
- **Status:** Accepted (owner, 2026-12-18), from P15's Linux checks. Adds a stand-in to the Linux key guard of ADR-0010, whose rules ADR-0087 shares with macOS; the guard still prefers the system's key store and never shows a prompt.

## Context

- The Linux guard keeps its wrap key in the login keyring through the Secret Service (ADR-0010). It never asks the user, so a missing or locked keyring leaves each sealed store in memory alone.
- A PC that logs in by itself keeps the keyring locked, as no password opened it. Both test PCs do, so clipboard history, Quick-fill and learned words kept nothing there.
- Chrome also falls back on Linux when no keyring opens: its `basic` store seals with a key built into the program, so whoever reads the disk reads that data.

## Decision

1. **The store first:** a new data key is wrapped with the keyring's wrap key whenever the keyring answers.
2. **The spare:** while no keyring runs, none is named `default`, or it is locked, a random wrap key in `keyguard/wrap.key` in the data folder stands in. The file is this user's alone (0600), in a folder that is this user's alone (0700), and is made only then.
3. **Both are tried:** opening a data key tries the keyring's keys, then the spare's, so data kept while the keyring was locked still opens once it unlocks.
4. **Safe on disk:** the folder opens through a checked handle and the file relative to it, never through a link. A new spare is written whole to a draft, linked to its name and synced, and an existing one is never replaced.
5. **No stand-in for faults:** a slow keyring or any other error still gives `Unavailable`, so a passing fault never weakens a working keyring.

## Consequences

- An autologin PC keeps its history and Quick-fill across runs.
- Whoever can read the disk, or the data folder of a portable copy, can open what the spare wrapped; any program of the same user could already read the unlocked keyring.
- A data key the spare wrapped stays so after the keyring unlocks; deleting that store's data starts a new key under the keyring.
- A store first made while the keyring was unlocked still waits for it on a day it stays locked, and says so, as before.
- macOS is unchanged: its login keychain opens with the session.

## Alternatives

- **Memory alone while the keyring is locked:** loses every copy at each quit on an autologin PC; refused (owner).
- **Ask the user to unlock the keyring:** a prompt at each start, which the owner cannot answer without a password; refused.
- **A fixed key in the program, as Chrome's `basic` store does:** anyone with the program could open every PC's data; refused.
