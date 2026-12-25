### English texts, the fallback for every other language (ADR-0017); all three files hold the same keys.
### A key `group.name` in code is message `group`, attribute `name`.

## The product's name, written once and shared by the texts below.
-app = KeyXtend

## Named keys by board.toml id, the shortcuts layer's Next key and the page readers hear after it ($page of $pages), then .empty for a character key that types nothing now: the name that tips and screen readers use.
## A name ending in -windows, -macos or -linux is that system's own, read before the plain name (ADR-0065).
key =
    .esc = Escape
    .bksp = Backspace
    .tab = Tab
    .del = Delete
    .caps = Caps Lock
    .enter = Enter
    .shift = Shift
    .rshift = Right Shift
    .up = Up arrow
    .menu = Menu key
    .ctrl = Ctrl
    .ctrl-macos = Control
    .win-windows = Windows key
    .win-macos = Command
    .win-linux = Super key
    .alt = Alt
    .alt-macos = Option
    .lang = Language
    .space = Space
    .altgr = Alt Gr
    .left = Left arrow
    .down = Down arrow
    .right = Right arrow
    .rclick = Right click by holding
    .grab = Grab: drag and drop, select text
    .shortcuts = Shortcuts
    .mic = Dictation
    .clip = Clipboard history
    .snip = Screen snip
    .fill = Quick fill
    .settings = Settings
    .power = Power
    .dpad = Scroll pad
    .layer-next = Next page
    .layer-page = Page { $page } of { $pages }
    .empty = Empty key

## The short word on a key without an icon, as real keyboards print it; a system's own ends in its name.
label =
    .esc = Esc
    .esc-macos = esc
    .bksp = Back
    .tab = Tab
    .del = Del
    .caps = Caps
    .enter = Enter
    .shift = Shift
    .rshift = Shift
    .up = Up
    .menu = Menu
    .ctrl = Ctrl
    .ctrl-macos = control
    .win-windows = Win
    .win-macos = cmd
    .win-linux = Super
    .alt = Alt
    .alt-macos = option
    .altgr = AltGr
    .altgr-macos = AltGr
    .left = Left
    .down = Down
    .right = Right
    .rclick = Right click
    .grab = Grab
    .shortcuts = Shortcuts
    .mic = Dictation
    .clip = Clipboard
    .snip = Snip
    .fill = Fill
    .settings = Settings
    .power = Power

## What a key says after its name; .keys is a shortcut's tip, its $name and then the $keys it sends.
tip =
    .keys = { $name } ({ $keys })
    .later = Coming in a later version
    .one-lang = Only one keyboard language is installed
    .mouse-off = Mouse assist is off
    .scroll-off = The scroll pad is off
    .no-shortcuts = No shortcuts are chosen
    .power-off = The power key is off
    .fill-off = Quick-fill is off
    .voice-off = Dictation is off
    .snip-off = Screen snip is off
    .rclick = Hold still to right-click; short clicks stay normal
    .grab = Press to pick up, move, then click to drop

## The shortcuts' names for tips and screen readers, by id.
shortcut =
    .copy = Copy
    .paste = Paste
    .cut = Cut
    .copy-term = Copy (terminal)
    .paste-term = Paste (terminal)
    .select-all = Select all
    .undo = Undo
    .redo = Redo
    .copy-all = Copy all
    .cut-all = Cut all
    .delete-all = Delete all
    .find = Find
    .save = Save
    .print = Print
    .emoji = Emoji
    .switch-app = Switch app
    .show-desktop = Show desktop
    .file-explorer = File Explorer
    .lock-pc = Lock PC
    .task-manager = Task Manager
    .file-explorer-linux = File manager
    .lock-pc-linux = Lock screen
    .task-manager-linux = System monitor
    .file-explorer-macos = Finder
    .lock-pc-macos = Lock screen
    .task-manager-macos = Activity Monitor
    .close-window = Close window
    .new-tab = New tab
    .close-tab = Close tab
    .reopen-tab = Reopen closed tab
    .refresh = Refresh
    .zoom-in = Zoom in
    .zoom-out = Zoom out
    .f1 = F1
    .f2 = F2
    .f3 = F3
    .f4 = F4
    .f5 = F5
    .f6 = F6
    .f7 = F7
    .f8 = F8
    .f9 = F9
    .f10 = F10
    .f11 = F11
    .f12 = F12

## Keys a shortcut's tip names when no key label does, as keyboards print them; letters, digits and F1 to F24 show as themselves.
keyname =
    .period = .
    .numplus = Num +
    .numminus = Num -
    .space = Space
    .insert = Ins

## A shortcut's tip: what joins the keys pressed together, then what joins its steps.
combo =
    .join = +
    .then = {", "}

## Arabic marks by name, which screen readers say for a key that types them; .join links marks typed together.
mark =
    .fathatan = Fathatan
    .dammatan = Dammatan
    .kasratan = Kasratan
    .fatha = Fatha
    .damma = Damma
    .kasra = Kasra
    .shadda = Shadda
    .sukun = Sukun
    .join = {" with "}

## Top-bar buttons, the resize corner and the bubble, by icons.toml [bar] id.
bar =
    .grip = Move the keyboard: click, move, click
    .mode = Switch to dark mode
    .mode_on = Switch to light mode
    .smaller = Smaller
    .bigger = Bigger
    .minimise = Minimise to a bubble
    .close = Hide the keyboard
    .corner = Resize: click, move, click
    .bubble = Show the keyboard

## The size presets in the top bar, in [keyboard] presets order: the letter each button shows, then its name.
size =
    .s = S
    .m = M
    .l = L
sizename =
    .s = Small
    .m = Medium
    .l = Large

## A size button's tip: its name, then the size it gives or the size now.
size-tip = { $name } · { $size }

## The D-pad's arrows and its Stop button, by icons.toml [dpad] id.
dpad =
    .up = Scroll up
    .right = Scroll right
    .left = Scroll left
    .down = Scroll down
    .stop = Stop scrolling

## The chip lane on the top bar: a chip's name for screen readers ($word is its text), also in forget mode.
## Then the More and Undo chips, the lane's name while it offers nothing, and a password box's note.
chip =
    .name = Suggestion: { $word }
    .forget-name = Forget: { $word }
    .more = More emails
    .undo = Undo
    .none = No suggestions
    .locked = Password box: nothing is suggested or learned

## The suggestions menu's name, as its button says it and inside a sentence.
-words-menu = Suggestions menu
-words-menu-inline = suggestions menu

## The suggestions menu: its button, its rows with their short labels, and the Cancel that ends forget mode or closes
## the email list.
words =
    .menu = { -words-menu }
    .forget = Forget a word
    .forget-short = Forget
    .cancel = Cancel
    .pause = Pause learning
    .pause-short = Pause
    .resume = Resume learning
    .resume-short = Resume
    .off = Turn suggestions off
    .off-short = Off
    .on = Turn suggestions on
    .on-short = On

## Light, dark or following the system, by [ui] mode value.
mode =
    .light = Light
    .dark = Dark
    .auto = Auto

## Window titles, which screen readers announce.
window =
    .keyboard = { -app } keyboard
    .bubble = { -app } keyboard (minimised)
    .notice = { -app } notice
    .menu = { -app } menu
    .list = Keyboard languages
    .tip = { -app } tip
    .pointer = Pointer helper
    .outline = Scroll outline
    .clip = { -app } clipboard history
    .fill = { -app } Quick-fill
    .voice = { -app } dictation bar
    .voice-panel = { -app } dictation settings
    .snip-panel = { -app } screen snip settings
    .snip-screen = { -app } frozen screen
    .snip-bar = { -app } capture bar
    .snip-hint = { -app } capture hint
    .snip-strip = { -app } snip actions
    .snip-count = { -app } countdown
    .snip-record = { -app } record bar
    .snip-edge = { -app } recording edge
    .snip-editor = { -app } snip editor
    .snip-ask = { -app } snip question
    .shadow = { -app } window shadow
    .settings = { -app } Settings

## What screen readers name the cover that ends a move or resize.
catch = Click to finish moving or resizing

## The mode badge beside the pointer: its word while Grab holds a press down, the scroll pad's speed, and what joins
## its parts for screen readers.
badge =
    .holding = Holding
    .slow = slow
    .fast = fast
    .join = {", "}

## The tray menu's rows; Dictation opens the Voice panel, Screen snip the Snip panel and Settings its window.
tray =
    .show = Show keyboard
    .voice = Dictation
    .quit = Quit
    .snip = Screen snip
    .settings = Settings

## Buttons on a notice.
button =
    .retry = Try again
    .ok = OK
    .yes = Yes
    .no = No
    .check = Check
    .later = Later
    .quit = Quit
    .open-page = Open the page
    .close = Close
    .got-it = Got it
    .no-more = Don't show again

## The notice banner: how many more notices wait behind the one it shows.
## Plural forms select on $form, which is $more as the CLDR rules read it; $more is at least 1.
banner =
    .more = { $form ->
        [one] { $more } more notice
       *[other] { $more } more notices
    }

## Paged lists: the page buttons, and the page number between them.
page =
    .back = Previous page
    .on = Next page
    .of = { $at } of { $count }

## Notices by kx-module-api key. $module is a module name, $keys a list of setting names, $lang a language name, $app another app's name, $site a translate site's name and $version a version's numbers.
notice =
    .settings-reset = Some { $module } settings were not valid, so they went back to their defaults: { $keys }.
    .settings-restored = The settings file was damaged, so its last good copy was restored.
    .settings-defaults = No settings file could be used, so the default settings are in use.
    .settings-newer = The { $module } settings come from a newer version. They are kept, and the defaults are used for now.
    .settings-unsaved = Settings could not be saved, so changes last only until the keyboard closes.
    .settings-locked = Another program is using the settings file. Default settings are in use, and nothing is saved.
    .module-failed = { $module } stopped after an error. Everything else still works.
    .module-locked = { $module } is off for now, as this computer did not unlock its saved data. Everything else still works.
    .keys-not-sent = Some keys did not reach the app in front. Check what was typed.
    .word-no-key = This keyboard layout has no key for a letter in that word, so it was not typed.
    .lang-not-switched = The app in front could not switch the language.
    .mouse-hook-failed = Mouse assist could not start, as the system refused its mouse watcher. Try the key again.
    .mouse-hook-setup = Mouse assist needs a one-time system setup. Enter the password you sign in to this computer with, in the window that opened, then tap the key again.
    .mouse-none = Mouse assist found no mouse, and a touchpad alone is not enough. Connect a mouse, then tap the key again.
    .mouse-reset = Mouse assist hit an error, so its modes turned off. Tap a mode key to start it again.
    .mouse-stopped = Mouse assist stopped after an error. Restart { -app } to use it again.
    .scroll-point = Point at what you want to scroll, then tap an arrow.
    .scroll-none = Nothing to scroll there.
    .scroll-end = Already at the end.
    .scroll-failed = The scroll pad hit an error. Tap an arrow to try again.
    .scroll-stopped = The scroll pad stopped after an error. Restart { -app } to use it again.
    .power-failed = The system's power dialog could not open.
    .power-stopped = The power key stopped after an error. Restart { -app } to use it again.
    .words-damaged = The learned words file was damaged, so learning starts again from empty.
    .words-missing = The word list for { $lang } is missing, so suggestions come only from the words you type.
    .words-locked = Learned words could not be unlocked, so nothing learned is saved this time.
    .clip-damaged = Part of the clipboard history was damaged, so those entries were removed.
    .clip-locked = Clipboard history could not be unlocked, so copies are not kept this time.
    .voice-texts-damaged = Part of the dictation history was damaged, so those texts were removed.
    .voice-numbers-damaged = Part of the dictation measurements was damaged, so the affected card checks, model comparisons or usage counts start over.
    .voice-locked = Dictation history could not be opened, so texts are not kept this time.
    .voice-unsaved = Dictation history could not be saved. It will be tried again with the next change.
    .hidden-run-windows = { -app } was started from inside { $app }, where Windows hides what { -app } saves, so nothing is saved this time. Quit { -app }, then start it from the Start menu.
    .hidden-copy = A hidden copy of { -app }'s data is in { $app }'s folder. Delete it for good?
    .hidden-copy-failed = The hidden copy in { $app }'s folder could not be deleted. { -app } will ask again next time.
    .vault-damaged = Quick-fill's saved entries were damaged, so they were set aside. You can bring them back from your backup.
    .vault-check = Do you still remember your Quick-fill backup password?
    .vault-offer = Protect your Quick-fill entries with a locked backup?
    .vault-backup-damaged = Quick-fill's backup settings were damaged; set up the backup again.
    .translate-ask = Translate opens { $site } in your browser and sends it the text you selected.
    .translate-failed = The translate page did not open.
    .news-ask = May { -app } look for new versions? Once a week, or sooner if the last try failed, it reads one small file from its page on GitHub, which then sees this computer's IP address, as with any web page. Nothing is downloaded or installed.
    .news-newer = { -app } { $version } is out. You can get it from its download page.
    .news-newest = You have the newest version of { -app }.
    .news-unreached = { -app } could not read its page, so it cannot tell whether a new version is out. Check the internet connection, then try again.
    .news-page-failed = The download page did not open in your browser.
    .scale-waits = The display scale changed, and { -app } takes the new one only when it starts. Quit { -app }, then start it again from your apps.
    .simple-installed-windows = { -app } runs the simple way, so it stays below the Start menu and cannot type into apps run as administrator. To change this, run the installer again and choose "Yes, full powers".
    .simple-portable-windows = The portable { -app } stays below the Start menu and cannot type into apps run as administrator. To change this, install { -app } and choose "Yes, full powers".

## The system's own message when { -app } cannot start; no window of ours can show then.
start =
    .failed-windows = { -app } could not start. To type now, turn on the On-Screen Keyboard of Windows: Settings, Accessibility (Ease of Access on Windows 10), Keyboard.

## Module names by module id; an id not listed shows itself.
module =
    .kernel = { -app }
    .clipboard = Clipboard history
    .keyboard = Keyboard
    .layouts = Keyboard layouts
    .mouse = Mouse assist
    .news = New-version check
    .power = Power key
    .predict = Word suggestions
    .scroll = Scroll pad
    .selection = Selection helper
    .snip = Screen snip
    .ui = Appearance
    .vault = Quick-fill
    .voice = Dictation

## The language key's designs, by [keyboard] lang_key value.
langkey =
    .carousel = Carousel
    .cycle = Cycle
    .list = List

## The space bar: the language, then the layout.
lang =
    .space = { $lang } · { $layout }

## Theme names by theme id (kx-theme's tokens/themes/*.toml): model names stay, plain words are translated.
theme =
    .native = Native Adaptive
    .et66 = ET66
    .dolch = Modern Dolch

## Lists: what joins two items, the end of a list that leaves $more items out, and a list that names none.
## Plural forms select on $form, which is $more as the CLDR rules read it; $more is at least 1.
## In a sentence, list.and-join joins a list's items and list.and comes before the last one, as CLDR's list patterns end.
list =
    .join = {", "}
    .and-join = {", "}
    .and = {" and "}
    .more = { $list } and { $more } more
    .count = { $form ->
        [one] { $more } setting
       *[other] { $more } settings
    }
