# 104. Wayland types accents by dead keys and Caps Lock, and voice pastes the rest

- **Date:** 2026-12-18
- **Status:** Accepted (2026-12-18), from P15's Linux voice checks. Refines ADR-0075 decision 3, and ADR-0048 decisions 4 and 6.

## Context

- On Wayland no client may lend a keycode to a character, so a text holding one the layout lacks was refused whole (ADR-0075 decision 3). X11 lends a spare keycode and types all of them.
- French dictation meets this at once: the French layout has no key for "É", "Ê" or "œ". So does an English dictation while the Arabic layout is in front.
- The desktop's own layouts hold more than their plain keys show: dead keys type "ê" and "Ï", and Caps Lock turns the French "é", "ç" and "à" keys into "É", "Ç" and "À".

## Decision

1. **Dead key, then letter.** A letter with no key of its own goes as its dead key and its letter, from the adapter's table (`keymap.toml`). A test checks the table against X11's own Compose file.
2. **Caps Lock around one press.** A capital that only Caps Lock gives goes as Caps Lock, its key, Caps Lock, and Caps Lock ends as the user left it.
3. **Voice pastes the rest.** When the keyboard stops before a character with no key, its answer says so (`TextDone.lacks`), and the voice module pastes what is left through the clipboard history (ADR-0048). A rest is never typed again, as no key has it, and never pasted into a password box.
4. **Nothing is erased for nothing.** Before a picked word erases what it replaces, the keyboard asks the injector whether it can type that word (`InputInjector::types`). A word it cannot type leaves the text as it is, and a notice says why.

5. **An empty clipboard takes a paste too.** ADR-0048 refuses to paste while the history cannot name what is there, as it may be a picture. The history now asks the system whether the clipboard surely holds nothing (`Clipboard::empty`), as right after a sign-in; Linux answers, and the other systems keep typing then. GNOME keeps a text of no length on for an app that closed before it gave its copy, and that counts as nothing too.

## Consequences

- French types its capitals and accents on Wayland. What its layout still lacks: "œ", "Œ", "…", "–", "—" and the two no-break spaces, which a dictation pastes.
- Arabic's layout lacks the curly quotes, and the US layout lacks "é", the curly quotes, "…", "–" and "—".
- A suggestion such as "cœur" still shows on Wayland, but a click on it only says that the layout has no key for it.
- A connection cut between the two Caps Lock presses leaves Caps Lock on.
- X11, Windows and macOS type every character, so they never answer `lacks`.
- While a private copy or a picture the history did not keep is on the clipboard, a rest is not pasted; the bar says the text stopped, with Copy.

## Alternatives

- **Paste every dictation on Wayland:** it borrows the clipboard each time, for texts the keys can type; refused.
- **Switch the layout for one word:** KDE and GNOME show it on screen and apps may hear it, and no layout of the user's may have the character; refused.
- **Ctrl+Shift+U and the character's code:** only GTK apps know it; refused.
