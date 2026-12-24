# 109. Windows people get KeyXtend from the website, then from winget

- **Date:** 2026-12-21
- **Status:** Accepted (2026-12-21), with the release design and P14 task 16. Adds the winget listing to ADR-0116's installer.

## Context

- The installer is unsigned, so a download from the website shows Windows' blue warning until enough people have run that very file. winget, Windows' own installer by command, is free, and a program from its list should install without that warning; one real install must prove it before the website says so.
- winget runs an installer without questions, so full powers must never come from it unasked (ADR-0108, ADR-0116 decision 3).

## Decision

1. **The website first.** Each release puts the installer on its GitHub release page, and the website links to it. winget follows once the release is up, and the website shows its command with a Copy key only once the listing is live.
2. **The listing is made, never written by hand.** `cargo xtask dist winget` writes winget-pkgs' tree under `target/dist/winget`: the version, the installer, the default locale (`en-US`) and one locale per other language (`fr-FR`, `ar-SA`). The version comes from the workspace, the address from the repository, the tag and the installer's name, and the SHA-256 from the built installer, whose own version facts must say the same version. Every fixed value, schema 1.28.0 and its limits live in `packaging/windows/winget/listing.toml`, and the texts in `texts.toml` in EN, FR and AR.
3. **An install by winget goes the simple way.** The listing adds no switch: winget's own lines for Inno already hold `/NORESTART`, and Inno restarts by itself only when very silent. The description gives the whole commands for a first install with full powers: `winget install --interactive` or `--custom /FULLPOWERS`. `--location` is refused, as full powers need Program Files.
   - Once a version is installed, `winget install --interactive` does not run its installer again: winget turns it into an upgrade, finds nothing newer and stops (`UpdateFlow.cpp`), even with `--force`. Full powers then come from the website's installer, or from `winget upgrade --interactive` when the next version is out, and the description says so.
4. **A removal by winget** runs the line Inno writes among Windows' programs (`unins000.exe /SILENT`), which no listing can change: the data question still shows, with Keep first, and any restart is asked first.
5. **Submission waits for the owner's yes,** after the release is up: the made folder goes to `microsoft/winget-pkgs` by a pull request, and one real install by its command follows.

## Consequences

- A new installer changes the fingerprint, so `dist windows` empties the listing with the rest of its folder, and the listing is made again from the new file.
- The id `SamiRajichi.KeyXtend` and the moniker `keyxtend` never change once listed, like the installer's `app_id`.
- winget reads each file's type from its first line as well, in the letter case of `ManifestType`; the schema's own address is in lowercase, but winget-pkgs' files and ours keep the case.
- Microsoft's checks of a listing can take days; neither they nor the listing hold the announcement back.
- Like any silent install, a winget install skips the installer's agreement page (ADR-0116); the listing links the agreement in each language. winget's `Agreements` field could show it before the install, which the owner may choose later.

## Alternatives

- **The Microsoft Store:** moved after 1.0 ([F19](../items/F19.md)).
- **Scoop:** dropped with the release design.
- **`/FULLPOWERS` in the listing's switches:** a silent install would then add a certificate unasked; refused.
