# Settings window, themes and languages — design (P13)

Decided with the owner on 2026-11-28, from a review of every setting (27 of 250 picks changed) and the mock-up [`design/settings.html`](../../../design/settings.html). This file details spec §3.5, §3.6 and §8.6 and the roadmap's Phase 13 lines; where they differ, this file wins. Every number below is a setting or a theme token unless it says otherwise.

## Why

- Every behaviour is already a setting with a default and safe limits, but a user can change one only by editing a file, which a user with clicks only cannot do.
- Users forget which settings exist; a window that shows the useful ones, in the keyboard's language and theme, lets each user keep only what they like.
- References: the phone's and the system's own settings (changes apply at once, a list of sections, sub-pages with Back), Windows 11 Settings and macOS System Settings (a left list of sections), and P8's tick-then-act lists.

## Goals, non-goals, anti-goals

- **Goals:**
  - one window reaches every chosen setting in at most two clicks from its section;
  - every value is a bounded choice: steppers, segmented choices, switches and buttons, never a slider or a free number;
  - changes apply at once and show on the keyboard;
  - the theme is chosen in Settings, with a picture of each theme in light and dark;
  - the user reorders shortcuts by priority, keeps only the keyboard parts they like, and edits three lists (apps that need real key presses, email endings, the Translate language);
  - every text in EN, FR and AR, in the keyboard's language; Arabic reads right to left in place;
  - one design for every platform: texts never name an operating system, and what differs comes from the platform's tables.
- **Non-goals in P13 (owner, 2026-11-28):**
  - a quick settings strip, and the top bar's palette button (both dropped);
  - the voice dashboard, a Quick-fill PIN, a low-memory mode, a quiet restart after a theme change, a backup of the whole keyboard (later items);
  - new shortcuts, more shortcut pages, or hiding shortcuts (reorder only);
  - settings the owner marked Hide (they stay in the file) or Leave where it is (they stay on their panel or key);
  - a backdrop (Mica, Acrylic) choice, and following the system accent (both hidden).
- **Anti-goals (a failure even if it works):**
  - a control that needs scrolling, dragging, a slider, a right-click or the physical keyboard;
  - a value out of range reaching the file, or a refused value lost without a word;
  - the keyboard's language following our own Settings window instead of the app the user types into;
  - focus left on Settings, or given to a stale window, when Settings closes;
  - a text that says "Windows" where a neutral word works; an operating system's name or key hard-coded in a module;
  - the corner handle, the grip, Minimise or Close hidden or removed.

## What the user sees

### Opening and the window

- The side block's gear key opens Settings (today its tip says "Coming in a later version"), and so does a new **Settings** item in the tray menu, which matters when the side block is hidden.
- Settings is a separate window with its own icon, drawn at run time from the `settings-2` icon on the theme's accent tile and set on the window, so the taskbar shows it. It is the one window that takes focus (ADR-0013); a second open brings it forward.
- It carries the theme in front as strongly as the keyboard: plate, keycap controls, shadows, insets and each theme's fonts.
- Header: the icon, a grip (click, move, click, as the keyboard's), "Settings" and the section's name, Minimise and Close. No maximise.
- Layout (owner, 2026-11-28): a left rail of section keys, the current one lit, and the page beside it (the mock-up's layout A), so any section is one click away. A Home grid of tiles (layout B) was the alternative.

### Pages

- Each section page shows its main rows, at most `[ui] page_rows` (5) per page; short pages are padded. The page buttons (◀, "1 of 2", ▶) sit centred under the page, never beside the rail (owner, 2026-11-28); a note or a left action (Clear) sits at the left of that footer, the page's actions at its right. Page numbers use Western digits, also in Arabic ("1 من 2").
- A section with advanced rows has an **Advanced** button; its Advanced page has Back.
- A stepper shows the value with its unit and, in muted text, its range; − or + dims at the end. A refused write (a pair the check ties) keeps the old value and says why on the row, in the keyboard's language.
- Changes apply at once. Only the shortcut order waits for its own **Save order (n)**.

### Sections and rows

Defaults are today's; ranges are the ones each `settings.rs` checks.

1. **Look:** Theme (three cards, each with a light and a dark picture of the keyboard drawn live from its tokens, so a picture never drifts from the real theme); Light · Dark · Follow the system.
2. **Sounds and effects:** Sound volume; Key sound; Right-click sound; Grab pick-up and drop sounds; Hold ring. Advanced: Mode badge; Button tips.
3. **Keyboard:** Size, with **Reset size**; Repeat wait; Repeat speed; Bubble corner; **Arrange shortcuts**; **Keyboard parts**. Advanced: **Apps that need real key presses**; Pause between fast Backspaces.
4. **Languages:** Language key design (Carousel · Cycle · List), each drawn as its key.
5. **Mouse assist:** Hold time, in 0.1 s steps (a named step beside `HOLD_MS`).
6. **Scroll pad:** Slow and fast speed; Stop after (Never, or a time); Stop at the end; Stop on any click.
7. **Word prediction:** Word suggestions; Learn my words; Number of chips; **Email endings**. Advanced: uses before a word is suggested, forget unused words after, words looked back, most emails kept, letters before an email shows.
8. **Clipboard history:** Keep texts for; Keep pictures and files for; Most items; the system's clipboard shortcut opens our history (its keys shown from the platform's table). Advanced: disk space, free space kept, largest item, following an app's clear, joining, row title, preview and thumbnail sizes.
9. **Quick-fill:** **Backup page** (the page Quick-fill opens); Made password length. Advanced: when to check, remind me later, shortest backup password, pause between fields, most entries, most fields, longest field.
10. **Selection helper:** the helper; its Copy, Cut, Paste and Translate keys; Paste at the caret and how long it stays; also while minimised; **Translate into**; Translate site.
11. **Voice typing:** Voice typing on or off; **Open the Voice panel**. Advanced: the helper's waits (answer, model load, warm-up), the cloud's wait and tries, piece length and padding, the history joiner.
12. **Snip:** **Open the Snip panel**. Advanced: unsaved snips kept, free space kept, undo steps, smallest region side.
13. **Features and system:** **Features on or off**; **Open my settings folder**. Advanced: log detail and log size.

### Sub-pages

- **Arrange shortcuts:** every shortcut the platform knows, as tiles in their current order. A click ticks a tile and shows its number (1, 2, 3…); a second click unticks and renumbers. **Save order (n)** puts the ticked ones first, in tick order, and the rest keep their order after them; the result flows into the same pages by each page's room, and the keyboard shows it at once. **Clear** drops the ticks.
- **Keyboard parts** (the minimal keyboard): switches for the size buttons (−/+ and S M L), the light/dark button, the word-actions button and the side block, with a live drawing of the top bar. The grip, Minimise, Close and the corner handle always stay. Freed room goes to word chips (about 7 instead of 5).
- **Apps that need real key presses:** a paged list with Remove. **Add** lists the apps open now, by the platform's app id and the window's own icon; ticking rows and **Add (n)** adds them. No typing, so every app added exists.
- **Email endings:** a paged list with Remove, up to the setting's 20. **Add** opens one line typed with the keyboard and a check that the text looks like name.com.
- **Translate into:** the user's own languages first (EN, FR, AR, then the keyboard's other layouts), then the rest of the site's languages in their own names, paged. The Translate keycap shows the target's short badge (for example AR) and its tip names it ("Translate into Arabic"). The first Translate asks once, as today.
- **Features on or off:** one switch per feature. A feature that waits for another, or that a hidden run keeps off, shows why and a **Try again** (`KernelError::KeptOff` is named, not refused bare).

### The keyboard

- The top bar loses the palette button. S M L and −/+ show their size in the tip ("Medium · 125 %").
- One size everywhere: the corner handle, −/+, S M L and Settings all change `[keyboard] size`; Settings shows it live, and the top bar lights S, M or L when the size matches one.
- With the side block hidden, the tray's Settings item is the way in.

## Every platform

- Settings texts say "the system" ("Follow the system"), never an operating system.
- The bottom row's labels and the system key's icon come from a per-platform table in the adapter: Windows Ctrl · Alt · the Windows logo; macOS control · option · ⌘ command; Linux Ctrl · Alt · Super. No Apple or distribution logo (trademarks; Apple keyboards print ⌘). Shortcuts already work this way (ADR-0031).
- The clipboard shortcut's keys, the app ids in the real-key list, and the settings folder's opener come from the platform's port; macOS and Linux fill them in P15.

## How it works (the builder's calls, marked as such)

- **Approaches considered:**
  - A. A generic settings page model: each section's rows listed in a table file (key, kind, step, unit, section, page), read by one Rust view and one set of QML row parts, generalising the Voice panel's `options.toml` and `OptionRow` (P11). Ranges stay only in each `settings.rs`; a step that the check refuses is skipped. **Chosen:** one model serves every section and adding a row is a table line.
  - B. Hand-built QML pages per section: faster to start, but every range and step would repeat in QML, against the no-hardcode rule.
  - C. A schema exported from each module (ranges as data): the cleanest long term, but it reworks all twelve modules' settings now; kept as a later option.
- **Writes (my call):** a new request from the Settings window reaches the kernel, which validates, saves and applies the value. A module applies a change live where it can (the look and the keyboard's size already do), and the kernel restarts it otherwise; a burst of stepper clicks becomes one write after a short pause (a `[ui]` setting). The plan's first task measures a module restart before this is fixed.
- **Ranges and refusals (my call):** modules' checks stay as they are. A step is tried against the section's own check, as the Voice panel does; a refused step dims its button. The muted range shows the limits a value can really reach, found by trying steps (pairs included). A row the table ties to another (Fast speed above Slow speed) shows a translated hint naming that row when its button dims, so no module returns new message types.
- **Text and list values (my call):** the three Advanced rows that hold text or a list get bounded choices: the clipboard's separator (line breaks, space, comma, semicolon), the voice history's joiner (space, new line, none), and Quick-fill's check days as day chips to tick (kept rising). A value set by hand in the file that matches no choice shows as "Custom" and is kept.
- **Panels from Settings (my call):** Backup page, Open the Voice panel and Open the Snip panel open those panels themselves, with their own key rules (ADR-0040), so no secret is ever typed into the Settings window.
- **Focus (my call):** Settings is a normal, activating window, not topmost, spared by the window guard. The hub tracks the last front window that is not ours and gives focus back to it when Settings closes, instead of the token taken at start-up. The front-layout reader skips our windows, so the keyboard keeps the language of the app the user types into.
- **Theme pictures (my call):** drawn live in QML from the theme tokens, not image files, so nothing is parsed and a picture always matches its theme.
- **The paged list parts** move from the P1 test panel (G7: `Panel`, `PanelList`, `PopButton`, `pager`, `popspot`) into the Settings window, rebuilt to the mock-up's list design; `LayoutMirroring` goes, and gate G7 aims at the product's Settings window (ADR-0020).
- **Repair:** a malformed `version` in a section is read as the current version, so each value is repaired on its own instead of the whole section.
- **The settings file** gets a short header saying a value out of its range is put back to its default.

## Scope and parts

P13 is one part, one plan and one pull request (owner, 2026-11-28), with v0.9 as its version:

- **Settings:** everything above, the move of the P1 panel parts, the platform tables for key labels, the minimal keyboard, the theme in Settings, and the EN/FR/AR texts, all built on the one row model and one text map per language.
- **Hardening:** the two memory must-fixes (Arabic in front costs 4 / 8 MB cold; the first French and Arabic switches keep about 38 MB), a G8 language-switch reading, the Arabic text fixes (space bar order, cleaning short names and legends, harakat in short names), the tip miss after a look change, the guard's lift-back cap, the `waitForRendering` moves, and the checks P3 left.
- Where every other note in `docs/items/P13.md` goes is listed in that file.

## Security and privacy

- Settings shows values, never typed text, clipboard content or secrets; logs name a key and its new value only for non-text settings.
- The app list reads app ids and window icons from the system's window list; no file is parsed.
- A write goes through the same validation as the file; a refused value is never saved.

## Accessibility

- Every action is a short left click; every control has a role and a name in the keyboard's language; contrast is at least 4.5:1 in the six theme variants and follows high contrast.
- The keyboard's own keys drive Settings while it is in front: arrows move the highlight, Enter acts, Esc closes a sub-page, then the window.

## As built (P13, 2026-12-05)

Where the build settled or departed from the text above, in short lines. ADR-0063 to ADR-0071 hold the reasons.

- **Writes:** a burst of clicks becomes one write per section after `[ui] apply_ms` (400 ms), `[ui]` too; Quit sends what still waits. No section is live yet, so a write restarts its module; a Save button stays a fallback.
- **Logs:** a refused write names its keys and the kind of refusal, never a value.
- **Text and list values:** the voice history's joiner offers space and none only, as a typed line break would press Enter in the target app, and Quick-fill's check days are chips of 1, 3, 7, 14 and 30 days. The clipboard's separator offers none, dashes and stars, each a line between joined copies.
- **Features on or off:** each feature shows on, off, kept off, failed, blocked or waiting. Failed and kept off show why and a Try again; a waiting one's Try again acts on its provider when that failed, or names the provider when the user switched it off. Blocked shows its reason only, and essential modules are not listed.
- **Not live rows:** a row whose switch is off dims, does nothing and names that switch in place of its hint. Its hint fades toward the mock-up's 85 % only while it still reads at 4.5:1, as a flat 85 % fails in four variants.
- **Looks the owner judges against the mock-up:** Dolch's switch knob has a 1 px edge the mock-up lacks, kept for 3:1; the lit Dolch well's 8 px glow is not drawn; and the 3 px inset shadow shows as a 1 px band, as the inset ignores blur. The hands-on look check passed them on 2026-12-06, Arabic included.
- **Look:** the theme cards take three row slots with no head row, each with its line; high contrast keeps each mini keyboard in its theme's colours.
- **Arrange shortcuts:** it orders the shortcuts the saved pages hold; one left off the pages stays off, and a shortcut new in an update is not reached yet.
- **Keyboard parts:** the side block off also turns Right-click and Grab off, so no mode is left without its key. Each part hidden beside the lane frees one word chip, up to the top of the chips' range.
- **Size tips:** S M L and −/+ name their size, for example "Medium · 125 %".
- **Translate into:** 21 languages in their own names (`langs.toml`), with `translate_chars` off the pages; Hebrew left the list (owner, 2026-12-06), and a saved language the list no longer holds counts as none chosen. With no language chosen, the first Translate asks once with the user's languages and Later; the system's display language no longer picks it.
- **Buttons:** Backup page opens Quick-fill's backup pages, after showing a put-away keyboard. Open my settings folder goes through the folder reveal.
- **Clipboard shortcut:** its row shows "For example" and the platform's chord as small keycaps.
- **Focus:** the platform adapter notes the last front window that is not ours, and Settings' close finds it afresh; the hub keeps no token.
- **Memory:** the window is made at its first ask and kept, hidden at each close, and its text draws by distance field with grey edges (ADR-0068, ADR-0069).
- **High contrast:** a lit page or layout dot is `Highlight` and an unlit one the key's ink; Stop's speed dots stay as they were.
- **ET66:** `legend_2` was nudged so the corner legends keep 4.5:1 tucked to the face.
- **Tuning keys:** the give-back waits (`clip_give_back_ms`, `settings_give_back_ms`, `snip_give_back_ms`) stay off the pages.
- **Icons:** the mock-up's Lucide icons ship, nine of them added after a licence check; only its circle-check still has the check as a stand-in. A starting feature's loader turns, and holds still with reduced motion.
- **Not built:** the keyboard paths of the Accessibility line; every control is clicked. A key that would drive the window, with no text field focused, brings up a footer note saying Settings works by clicking only (owner, 2026-12-05).
