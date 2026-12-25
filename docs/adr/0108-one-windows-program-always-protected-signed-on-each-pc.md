# 108. One Windows program, always protected, signed on each PC

- **Date:** 2026-12-20
- **Status:** Accepted (2026-12-20), with the owner's release design. Supersedes ADR-0003's build and development lines and ADR-0030's list of signing routes.

## Context

- ADR-0003 built the keyboard with `uiAccess="true"`, so Windows started it only signed and from Program Files. ADR-0030 left P14 to find a signature to pay for.
- The owner buys no certificate (2026-12-19). KeyXtend still goes out on Windows in four ways: installed with full powers, installed the simple way without them, as a portable folder, and from the Microsoft Store.
- Only the build that asked for uiAccess limited where its libraries, plugins and QML load from. The other ways would have run less protected, and less tested.
- [Windows](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-server-2008-R2-and-2008/dd834830(v=ws.11)) gives uiAccess only to a program in a protected folder, such as Program Files, whose signature leads to a certificate the PC trusts. [AutoHotkey's installer](https://www.autohotkey.com/docs/v2/Program.htm) makes such a certificate on each PC.
- Qt 6.11.2 reads and writes compiled QML (`.qmlc`) in a folder of the user, which any program of that user can change. [`QML_DISK_CACHE`](https://doc.qt.io/qt-6/qmldiskcache.html) can limit it to the units inside the program and its libraries.

## Decision

1. **One build.** The manifest is one file, `uiaccess/keyxtend.manifest` in the Windows adapter, and says `uiAccess="false"`. All four ways run the same program, which says in its log whether it has uiAccess.
   - Only full powers turn it on (5). The simple way and the portable folder stay unswitched and unsigned. So does the program in the Store's package, which the Store signs as a whole.
2. **Every release build is protected** (the cfg `kx_pinned`, `keyxtend::PINNED`), with or without uiAccess:
   - libraries named without a folder load only from the program's folder and System32;
   - Qt's plugins load only from the program's folder, and its QML modules only from there and the program itself;
   - Qt's outside variables are cleared, and Qt then takes no compiled QML from the disk (`QML_DISK_CACHE=aot`).
   - A release build that pins nothing does not compile. Only the gate-only builds, which never ship, find Qt through `PATH`.
3. **The stage refuses `.qml`, `.js` and `.mjs` files anywhere,** listed or not, and a stage whose program asks for uiAccess or would refuse the switch.
4. **uiAccess is switched on in a copy of the finished file, just before that copy is signed.** `uiaccess::switch` changes `"false"` to `"true"` in the program's own manifest, and nothing else.
   - A space inside the tag keeps the length, so no resource moves.
   - It finds the manifest by its resource type and id, so icons beside it, or the same text elsewhere, do not matter.
   - The manifest must be ours, byte for byte, in the form the linker writes back. Another encoding, comment or element is refused.
   - Its place must be plain: one section holds it, and no relocation changes it as Windows maps the program. So in a program as our linker writes it, the switch and Windows read the same bytes.
   - It refuses a program that is damaged or signed, that has no manifest or two, or that asks already. A refused program stays as it was.
   - It refuses a program that does not pin its folders: a pinned build holds `switch::PINS`, which its log also names, and no other build does.
   - There is one copy of it, in the Windows adapter. The installer's helper calls it, and `cargo xtask dev-install` takes in the same files by their path, as the build tool depends on no adapter (tidy rule D2).
5. **With full powers, the program is signed on each PC.** After a clear yes, the installer's helper does this as administrator, in the program's own protected folder:
   - Each run starts from an unswitched program that the installer brings again, as the switch refuses the one a first yes left. The keyboard is closed until the end: Windows does not let a running program's file be replaced.
   - First it deletes what an earlier run or a stop left: a copy, a key, a trusted certificate. The unswitched program needs none of them.
   - It makes a key that cannot be read out and a certificate that can only sign programs, and adds the certificate to the PC's trusted list.
   - It copies the program, turns uiAccess on in the copy, signs the copy and checks its signature as Windows does. It holds the copy all that time, so nobody swaps it.
   - It writes the copy through to the disk. Only then does the copy take the program's place, in one step. Until then the installed program is untouched, without uiAccess, and works.
   - The key is destroyed right after the signature, and on every way out. If a step fails, the copy and the certificate go too.
   - Removing KeyXtend, or installing it again the simple way, removes the certificate.
6. **Development** uses the same switch with `dev-install` and the owner's test certificate (`cargo xtask dev-cert`): it copies the stage, switches, signs and checks the copy, then installs that. The stage stays as it was made.

## Consequences

- One program is built, staged and tested, and it starts unsigned from any folder.
- Without uiAccess (the simple way, the portable folder, the Store) the keyboard stays below the Start menu and cannot type into administrator windows. Nothing in the app says so yet; P14 adds that notice.
- The libraries the program imports still load before its first line, by Windows' usual order. The stage check finds each beside the program or in System32, but only on the PC that builds.
- The Visual C++ runtime is not staged yet. On a PC without it, Windows also looks in the current folder and `PATH` before our first line runs; P14's Task 9 stages it.
- A stop at any moment of the signing leaves a keyboard that starts: the one without uiAccess, or the signed one. Switching the installed file itself could leave one that Windows refuses.
- Once signed, the program depends on its certificate. If that expires or leaves the trusted list, Windows refuses the program. So the certificate is made to outlast the PC, and installing again makes a new one.
- The manifest's form is now part of the release: if a new linker writes it another way, the app's tests and the stage fail, not a user's install.
- A portable folder or one in the user's profile can be changed by any program of that user, so the pins protect it less than Program Files does.
- The certificate made on each PC brings threats of its own; the helper's security note covers them.

## Alternatives

- **Two builds,** one with uiAccess: simple to read, but everything is built, staged and tested twice; refused.
- **Add a new manifest with Windows' resource calls** (`UpdateResource`): it rewrites the whole resource section, and only Windows can test it; refused.
- **Find the text anywhere in the file:** the same words stand in other places of the program; refused.
- **SignPath or a bought certificate:** refused for small projects in 2026, or paid every year; kept as ideas for later.
