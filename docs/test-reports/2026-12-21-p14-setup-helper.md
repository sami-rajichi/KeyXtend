# Test report: the setup helper on a real PC

- **Date:** 2026-12-21, on the development PC, with the owner's yes.
- **Windows:** Windows 11 Home Single Language 26H2, build 26300.10251; administrator approval mode, administrator protection off.
- **Build:** the stage of `p14/setup` (fix round 1), unsigned, copied as administrator into `C:\Program Files\KeyXtend-setup-test`.
- **How uiAccess was proven:** the program was started with an unknown option. Windows checks uiAccess as it creates the program, then the program stops at its command line, so it never reached the running keyboard. A refusal shows as "A referral was returned from the server".

## Steps

| # | Action | Expected result | Result |
|---|---|---|---|
| 1 | Start the unsigned copy | It starts, as it asks for nothing | Pass |
| 2 | `keyxtend-setup --sign` | Code 0, one certificate "KeyXtend on this PC" in the PC's trusted list: code signing only, an end entity, digital signature only, no key, valid 2001–2126 | Pass |
| 3 | Read the program's signature, then start it | Valid, by that certificate; Windows starts it with uiAccess | Pass |
| 4 | Bring the unswitched program again, sign again | Code 0; still one certificate, a new one | Pass, on the second run* |
| 5 | Start a copy with one byte changed after signing | Windows refuses it | Pass |
| 6 | `keyxtend-setup --remove`, then start the signed program | Code 0, no certificate of ours left; Windows refuses the program | Pass |
| 7 | Delete the test folder; count the other trusted certificates; look at the running keyboard | Folder gone; 68 before and after; the test keyboard still runs | Pass |

\* On the first run, step 4 ended with code 6 (in use) right after the program was copied, most likely the antivirus reading the new file; the helper changed nothing. The second run passed on its first try. The installer tries code 6 again a few times.
