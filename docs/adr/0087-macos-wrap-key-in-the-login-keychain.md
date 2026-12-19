# 87. macOS keeps the wrap key in the login keychain

- **Date:** 2026-12-17
- **Status:** Accepted (2026-12-17), from P15's macOS adapter; a friend's Mac check after P14 confirms it.

## Context

- The clipboard history, Quick-fill and the learned words are files sealed by a data key. Windows guards that key with DPAPI and Linux with one Secret Service item that holds a random wrap key (P15).
- macOS keeps secrets in the user's keychain, whose newer calls (`SecItem`) may ask the user for a password, and offer no switch that keeps every such question off for the login keychain.

## Decision

1. **One item of the login keychain holds a random wrap key**, as on Linux. The rules and the one worker thread both use live in `kx_platform_unix::keyguard`; only the keychain's own calls are macOS's.
2. **The older `SecKeychain` calls reach it**, with the keychain's questions turned off for our process first. A locked keychain, or one that will not trust us, reads as unavailable, so the history keeps memory alone and no box ever opens.
3. **Nothing else is kept there**: no typed text, no password, no clipboard copy.

## Consequences

- The same tested code seals the data key on both systems.
- macOS trusts an item's maker by its signature. A build signed with another identity, or with none, cannot open what an earlier one kept, so P14 must sign every Mac release with one identity.
- Apple calls the older functions deprecated, though its own tools still use them; a macOS that drops them leaves the guard unavailable, never open.

## Alternatives

- **`SecItem` with the data protection keychain:** needs an entitlement that only a signed, provisioned app has; kept for later.
- **A key file only the user can read:** weaker, as a copied disk would open it; refused while a keychain exists.
