# 121. The finished app is free, and its code stays view only

- **Date:** 2026-12-24
- **Status:** Accepted (owner, 2026-12-19, in the [release design](../superpowers/specs/2026-12-19-release-design.md)). Replaces what ADR-0030 says of selling the app; the rest of ADR-0030 stands.

## Context

- ADR-0030 made the code view only. It also says that the owner wants to sell KeyXtend, and leaves to P14 how a sold app is delivered and unlocked.
- On 2026-12-19 the owner decided for version 1.0: "Free for everyone. The code stays public to read, not to copy (ADR-0030). Opening it later stays possible."
- Only the design held that decision, so whoever followed a link to ADR-0030 read of an app that is for sale.

## Decision

1. **The finished app is free for everyone,** at home, at school and at work, on as many PCs as people like. It has no licence key and no part to pay for.
2. **The user agreement in `packaging/agreement/` is the licence that ADR-0030's decision 3 asks for.** People may use KeyXtend and give the unchanged file to others, and nobody may sell it.
3. **The code stays view only.** `LICENSE` and ADR-0030 hold as they are.
4. **What ships must still allow a closed app, sold or free,** as ADR-0030's decision 6 asks. So parts for non-commercial use only stay refused, and a later choice stays open.
5. **From ADR-0030 this replaces:**
   - the wish to sell in its context, and "before sales" in its decision 1;
   - how a sold app is delivered and unlocked, which it left to P14: there is nothing to unlock.
   - Its decision 7 stays: signing secrets, and the check of a licence key if one ever comes, live outside this repository.
   - What it asks before a first sale waits until something is sold.

## Consequences

- README links this decision, and CONTRIBUTING and the `kx-licence-check` skill say "free" with rules as strict as before.
- Selling a later version, or opening the code, needs a new ADR.

## Alternatives

- **Selling it:** the release's first goal is that anyone can find KeyXtend, install it and learn it alone, for free; refused.
- **Open source now:** anyone could copy, change and sell it, which ADR-0030 refuses. It stays possible later.
