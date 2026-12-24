# 114. The About page: the app opens its own fixed pages, and a page file may name a sub-page

- **Date:** 2026-12-20
- **Status:** Accepted (2026-12-20), from P14 task 7. Adds a way to the browser beside ADR-0041's decision 3, and a place and a row kind to ADR-0063's decision 1.

## Context

- The release design asks for an About page in Settings: the version, the new-version look, the maker, the website, a place to report a problem, the licence and the parts by others.
- Three of its keys open a web page. ADR-0041 gives `OpenLink` to single modules, and with it the `ui` module, which draws the window, could open any address.
- ADR-0063's page files place a row on a section's main or Advanced page, and every kind of row holds a control. About needs rows on a sub-page, and one that only says the licence.

## Decision

1. **The app opens its own pages.** The window asks by the key alone: the maker's page, the website or the problems page. The app holds their addresses, compiled in, and opens them through the platform's `WebLink`. No setting, file or module names an address, and `ui` gets no `OpenLink`.
2. **A page file may name a sub-page.** A row's `sub` puts it on a sub-page that holds rows, today only `about`. Such a row is not advanced, and it opens no other sub-page, as the way back leads to the section.
3. **A row may only say something.** The kind `text` has a name and a sentence, and takes no field of a control.
4. **A key that opened nothing says so,** until the next click. A page's row shows its address alone, which fits every look at the smallest window, while the footer says "The page did not open." beside the warning icon, and readers hear both on the row. A folder's row says that it did not open, with its last two names, also for Open my settings folder. Which folders may show stays ADR-0046's rule.

## Consequences

- The app itself is now a way to the browser, for three pages only; a test pins each key to its page.
- On a USB stick, which is no fixed drive, Parts by others opens nothing. Its row then names the folder.
- The rows move to the sub-page with their owner, so the look's switch still belongs to the news module.

## Alternatives

- **`OpenLink` for `ui`:** the window's module could open any address; refused.
- **The addresses in the page file:** a second place for the project's and the website's address; refused.
