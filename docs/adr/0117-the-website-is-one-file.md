# 117. The website is one file, and its plain text comes first

- **Date:** 2026-12-22
- **Status:** Accepted (2026-12-24): the builder, the desk and the whole book work on it, and the owner's check A passed.

## Context

- The website is also KeyXtend's book. People must be able to keep it and open it from a disk, without internet.
- It speaks English, French and Arabic, and tells names, versions and default times that change with the app.
- Some readers use a screen reader, print, or have no JavaScript. They need the same words as everyone.
- The page is public, so it may hold no personal data, and must load nothing that could follow its readers.

## Decision

1. **One HTML file** holds everything: texts, style, script, pictures and fonts, the last two as data addresses, and the app's own sound of a key as samples. `cargo xtask site` makes it from the sources in `site/`, with the table `[workspace.metadata.site]`.
2. **The plain text is the page.** The markup is the simple page in every language, English first, each with its own direction. The script builds the desk and the book from the same elements, so no words exist twice.
   - Outside the book these elements are the reading page, in the usual order of a good documentation: a bar, the list of chapters as an outline at the side, and a card for each lesson. That is style alone, so it is there without a script too.
   - The script adds what needs one: the pages under a chapter's name, the place one reads at, a field that finds words, and the ways between a card and its page of the book.
3. **Words stand only in `site/text/<language>.ftl`,** written as the app's texts are. Templates name them by id. The languages are the packages' list.
   - xtask reads them with `fluent-syntax`, the parser inside the app's Fluent crate, and fills them in with a small step of its own.
   - That step refuses what it does not fill in exactly as the real crate does. Tests hold the two together on every text of the app and on random files.
   - A text may hold three marks, `<b>`, `<key>` and `<a name="…">`. So each language keeps its own word order, and the template gives a link's address. A link to a page of the book remembers where the reader came from, so one click leads back.
4. **Facts are filled in.** Each comes from its own table:
   - the version, and the packages' names and addresses;
   - any setting's default, in the app's own words for its unit. Settings and xtask share that arithmetic in `kx-module-api`;
   - any text of the app, by its id, so the site always calls a key by the app's name;
   - any colour of a theme, in a style or in the script's data.
5. **Any fault stops the build,** and the last good file stays. The [security note](../security/site.md) lists what is refused.
6. **The page keeps its own rules:** a Content-Security-Policy that loads nothing from elsewhere and names its one style and one script by their SHA-256.
7. **Elements and attributes are on a list,** in `xtask/src/site/names.rs`. What is not there stops the build, so nothing that loads, sends or runs gets in by accident. A drawing (SVG) has its own list, in a page and in a file alike.

8. **The page is tested in a real browser.** `cargo xtask site test` opens the page, with the tests of `site/tests/` as a second script, in this computer's own Edge or Chrome, without a window and with a throwaway profile. `stills` saves pictures of named moments and `speed` measures them.
   - xtask speaks the browser's own protocol with a small client of its own, so no driver, no Node and no new crate is needed.
9. **A name of the app's leads to its way.** In a sentence it is a link to the page that shows how to reach it, by the table `site/ways.toml`. A name that leads nowhere stops the build, so a reader never meets a key or a page of Settings without its way.
10. **Pictures of the running app** stand in `site/pictures/shots`, one per lamp and language, or one for all languages (`lang = "all"`) where it shows no word.
    - Their marks are in `site/shots.toml`, and the numbers on them belong to the page.
    - `cargo xtask site stand-ins` draws what is not taken yet. The page to be published takes none of those.

## Consequences

- A picture weighs a third more inside the page. One of the app is written once, after the pages, however often it is shown; the site's own small ones stand where they are used. `limit_mb` holds the whole.
- Script changes a look only through classes or `element.style`; a `style` attribute in markup, or one set as text, is blocked.
- The whole file is read before the book shows, but only what lies open is laid out and drawn. Where scripts run, a picture of the app is a text (`<noscript>`) until a page that shows it comes near. So opening the book, and changing its language, takes no longer with more chapters; a test counts the pages that are touched.
- The browser reads such a picture only a moment after it was made. So the page says how large each is, and nothing is cut, placed or drawn by what was read of it; tests take that way in every window.
- Where no script runs, the plain text has all its pictures and a link leads to its page. A script that dies before the book lies there leaves less: the text comes after the style's `--wait`, from its top and not at the page the link names, and without the pictures of the app.
- The page carries letters and signs of others, so it ends with their licences, in the plain text. `cargo xtask site` takes them from the app's own table of notices and stops without one.
- `fluent-syntax` adds one crate to xtask and none to the project. It must be raised together with `fluent-bundle`, or the two may read differently.
- A text cannot choose by a number: no fact of the site is one. A plural word in a choice stops the build, since it could never fit.

## Alternatives

- **A site generator or a JavaScript bundler:** a second toolchain to install, trust and update; refused.
- **Several files:** simpler to build, but a saved copy loses its pictures and pages; refused.
- **The book first, with a separate plain page:** the words would exist twice and drift apart; refused.
- **The app's whole Fluent crate in xtask:** twelve more crates in this tool, only for the step that fills texts in; it serves its tests alone.
- **A Fluent reader of its own:** it was built first, and read some texts otherwise than the app without a word; replaced.
- **Markup typed in the texts:** a translator could then load or run something; three marks are enough.
