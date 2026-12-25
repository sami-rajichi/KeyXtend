### English texts of the Settings window (P13), loaded into the same bundle as en.ftl; all three files hold the same keys.
### A row's name is `set-<section>-<key>`, with its hint as `.hint`, a note under it as `.aside`, each choice or flag by
### its id and a card's line by its id and `-line`.

## The sections, by id, in rail order.
set-section =
    .look = Look
    .sounds = Sounds and effects
    .keyboard = Keyboard
    .languages = Languages
    .mouse = Mouse assist
    .scroll = Scroll pad
    .predict = Word prediction
    .clipboard = Clipboard history
    .quickfill = Quick-fill
    .selection = Selection helper
    .voice = Voice typing
    .snip = Snip
    .system = Features and system

## The controls: a page's buttons, a switch's words, a stepper's buttons for readers, and the sub-pages' actions.
set-control =
    .advanced = Advanced
    .back = Back
    .on = On
    .off = Off
    .custom = Custom
    .never = Never
    .minus = Decrease { $row }
    .plus = Increase { $row }
    .previous = Previous choice in { $row }
    .next = Next choice in { $row }
    .save-order = Save order ({ $count })
    .clear = Clear
    .add = Add
    .add-n = Add ({ $count })
    .remove = Remove
    .remove-item = Remove: { $name }
    .cancel = Cancel

## Arrange shortcuts: the line over the tiles, the line once saved, and a ticked tile for readers with its number.
set-arrange =
    .line = Click your favourite shortcuts in the order you want them. They come first; the rest keep their order after them.
    .saved = Saved; the keyboard shows the new order.
    .ticked = { $name } { $number }

## Keyboard parts: each switch and its hint, the side block's hint while off, the preview's note, its room for word
## chips, and the sample words its chips show, split at spaces.
set-parts =
    .sizes = Size buttons
    .sizes-hint = The −/+ lens and { size.s } { size.m } { size.l }.
    .mode = Light/dark button
    .mode-hint = The sun and moon on the top bar.
    .word-menu = Word-actions button
    .word-menu-hint = Hiding it also hides the { -words-menu-inline }, and leaves room for more word chips.
    .side = Side block
    .side-hint = The mouse keys block.
    .side-off = Without the side block, Settings opens from the tray.
    .note = The grip, Minimise, Close and the corner handle always stay.
    .room = { $form ->
        [one] Room for { $count } word chip
       *[other] Room for { $count } word chips
    }
    .words = the and please thanks see you soon

## The sub-pages that list items: the apps that need real key presses, the apps open now, the email endings with
## their count and the typed line, and the tag on Translate into's rows for the keyboard's own languages.
set-lists =
    .yours = Your keyboard
    .apps-line = In these apps, letters go as real key presses instead of text.
    .apps-none = No apps yet. Add one that ignores typed text.
    .apps-open = Apps open now
    .apps-pick = Click the apps to add, then Add.
    .apps-added = Already added
    .apps-closed = No other app is open now.
    .endings = Endings: { $count } of { $most }
    .ending-new = New email ending
    .ending-at = @
    .ending-type = Type it with the { -app } keyboard.
    .ending-ok = Looks like name.com

## Features on or off: each feature's hint, by its module's id.
set-feature =
    .mouse = Right-click and Grab by holding.
    .scroll = Scroll with the arrows.
    .predict = Word chips above the keys.
    .clipboard = Everything you copy, kept for later.
    .vault = Saved emails, passwords and details.
    .selection = Keycaps beside selected text.
    .voice = Speak to type.
    .snip = Screen snips and recordings.
    .power = The power key: sleep, restart, shut down.
    .news = Tells you when a newer version is out.

## The window's header: its line before the section's name, Minimise, Close and the grip.
set-window =
    .header = Settings · { $section }
    .minimise = Minimise
    .close = Close
    .grip = Move the window: click, move, click

## The shortcut example before a switch: the words before its keycaps, what joins the keys readers hear, and what they
## hear: those words, a colon, then the keys.
set-chord =
    .lead = For example
    .join = {" + "}
    .said = { $lead }: { $keys }

## The notes: the footer's, a newer section's, the one a key brings up, a refused or tied value's, a list's refusals,
## a feature's state and a folder that did not open.
set-note =
    .applies = Changes apply at once.
    .newer = A newer { -app } saved these settings, so they are read-only.
    .click-only = Settings works by clicking only: arrows, Enter and Esc do nothing.
    .refused = Not changed: this value was refused.
    .sign-in-off = Turned off in the desktop's startup apps. Turn it on again there.
    .sign-in-off-windows = Turned off in the system. To turn it on: Settings, Apps, Startup.
    .sign-in-off-macos = Turned off in the system. To turn it on: System Settings, General, Login Items.
    .sign-in-refused = The system did not let { -app } check or change this.
    .above = Stays above { $row }
    .below = Stays below { $row }
    .under = Turns on with { $row }.
    .listed = Already in the list
    .invalid-ending = An ending looks like name.com
    .full = The list holds { $count } at most.
    .left-out = { $form ->
        [one] One app could not be added: { $name }
       *[other] { $count } apps could not be added, including { $name }
    }
    .left-full = { $picks }. { $full }
    .kept-off = Kept off this time, as nothing is saved.
    .failed = It could not start.
    .blocked = It cannot start in this version.
    .waits = Waits for { $module }
    .waits-off = Waits for { $module }, which is off. Switch it on first.
    .switch-refused = Not changed: switching it on or off was refused.
    .starting = Starting { $module }…
    .looking = Looking…
    .folder = The folder { $folder } did not open.

## About: the version, or that no release was made of it, that line with what Look now does, the footer's note, and a page
## the browser did not open, as readers hear it on its row and the footer says it.
set-about =
    .version = Version { $version }
    .unreleased = Development build { $version }
    .said = { $version } · { $note }
    .browser = Pages open in your browser.
    .missed = { $address } did not open in the browser.
    .failed = The page did not open.

## A value's units, by the page's unit names, and a range from its lowest to its highest value.
set-unit =
    .seconds = { $count } s
    .minutes = { $count } min
    .hours = { $count } h
    .days = { $form ->
        [one] { $count } day
       *[other] { $count } days
    }
    .ms = { $count } ms
    .percent = { $count }%
    .pixels = { $count } px
    .mb = { $count } MB
    .gb = { $count } GB
    .words = { $form ->
        [one] { $count } word
       *[other] { $count } words
    }
    .texts = { $form ->
        [one] { $count } text
       *[other] { $count } texts
    }
    .range = { $low } – { $high }
