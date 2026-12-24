### English names and hints of the Settings window's rows (P13), section by section, loaded into the same bundle as
### en.ftl; all three files hold the same keys, named as the window's own file says.

## Look.
set-look-theme = Theme
    .hint = How the keyboard and its windows look.
    .native-line = Blends into the system
    .et66-line = Colour marks function
    .dolch-line = Real keycaps, pressable feel
set-look-mode = Light or dark
    .hint = Follow the system switches with the system’s own setting.
    .light = { mode.light }
    .dark = { mode.dark }
    .auto = Follow the system
    .aside = The sun and moon button on the keyboard’s top bar switches light and dark too.
set-look-software-drawing = Draw without the graphics card
    .hint = For a slow computer or a faulty card, without soft shadows. This one applies only when { -app } next starts.

## Sounds and effects.
set-sounds-sound-volume = Sound volume
    .hint = How loud { -app }’s sounds play.
set-sounds-sound-key = Key sound
    .hint = A soft click on every key press.
set-sounds-sound-rclick = Right-click sound
    .hint = A sound when a hold makes a right-click.
set-sounds-sound-pick = Grab pick-up sound
    .hint = A sound when Grab picks something up.
set-sounds-sound-drop = Grab drop sound
    .hint = A sound when Grab drops it.
set-sounds-hold-ring = Hold ring
    .hint = The ring that shrinks into the pointer during a hold.
set-sounds-mode-badge = Mode badge
    .hint = The label beside the pointer: Right-click, Grab, scroll speed.
set-sounds-tips = Button tips
    .hint = A short name shows when the pointer rests on a button.

## Keyboard.
set-keyboard-size = Size
    .hint = The corner handle, −/+ and { size.s } { size.m } { size.l } all change this same size.
set-keyboard-reset-size = Reset size
    .hint = Puts the keyboard back to its first size.
set-keyboard-repeat-delay-ms = Repeat wait
    .hint = How long a held key waits before it repeats.
set-keyboard-repeat-every-ms = Repeat speed
    .hint = Time between repeats; lower is faster.
set-keyboard-bubble-corner = Bubble corner
    .hint = Where the minimised keyboard waits.
    .left = Bottom left
    .right = Bottom right
set-keyboard-shortcut-pages = Arrange shortcuts
    .hint = Choose which shortcuts come first.
set-keyboard-side = Keyboard parts
    .hint = Show or hide buttons and the side block.
set-keyboard-key-apps = Apps that need real key presses
    .hint = Apps that ignore typed text, such as scrcpy.
set-keyboard-erase-gap-ms = Pause between fast Backspaces
    .hint = Gives slow apps time to keep up.

## Languages.
set-languages-lang-key = Language key design
    .hint = How the language key shows and changes the language.
    .carousel = { langkey.carousel }
    .cycle = { langkey.cycle }
    .list = { langkey.list }
    .carousel-line = Click the right side for the next language, the left side to go back.
    .cycle-line = Each click moves to the next language.
    .list-line = A click opens the list of languages.

## Mouse assist.
set-mouse-hold-ms = Hold time
    .hint = How long a press stays still before the hold acts.

## Scroll pad.
set-scroll-slow = Slow speed
    .hint = The scroll speed after the first click.
set-scroll-fast = Fast speed
    .hint = The speed after the second click; always faster than slow.
set-scroll-limit-s = Stop after
    .hint = Scrolling stops by itself after this time.
set-scroll-stop-at-end = Stop at the end
    .hint = Scrolling stops when the page ends.
set-scroll-stop-on-press = Stop on a click
    .hint = A click outside { -app }’s windows stops scrolling while Mouse assist is on.

## Word prediction.
set-predict-on = Word suggestions
    .hint = Chips above the keys finish the word you type.
set-predict-learn = Learn my words
    .hint = New words you type are suggested later. They stay on this computer.
set-predict-chips = Number of chips
    .hint = How many suggestions show at once.
set-predict-domains = Email endings
    .hint = Endings suggested after @, such as gmail.com.
set-predict-min-uses = Uses before a word is suggested
    .hint = A new word must be typed this many times first.
set-predict-forget-days = Forget unused words after
    .hint = Learned words not typed for this long are dropped.
set-predict-context-words = Words looked back
    .hint = How many earlier words guide the next suggestion.
set-predict-max-emails = Most emails kept
    .hint = Typed email addresses remembered for suggestions.
set-predict-min-start = Letters before an email shows
    .hint = Typed letters needed before an address is suggested.

## Clipboard history.
set-clipboard-keep-days = Keep copies for
    .hint = What you copy leaves the history after this time, unless pinned; your files stay where they are.
set-clipboard-media-days = Keep video and sound files for
    .hint = Copied ones can leave the history sooner, unless pinned; the files themselves stay.
set-clipboard-max-entries = Most items
    .hint = The oldest unpinned items go first.
set-clipboard-history-key = The system’s clipboard shortcut opens { -app }’s history
    .hint = The keys come from the system’s table.
set-clipboard-max-mb = Most disk space
    .hint = The history never grows past this.
set-clipboard-min-free-mb = Leave free on the disk
    .hint = Nothing new is kept when the disk is this full.
set-clipboard-max-entry-mb = Largest single item
    .hint = Bigger copies are not kept.
set-clipboard-clear-follow-s = Follow an app’s clear
    .hint = If the app you copied from clears the clipboard within this time, that copy is deleted at once.
set-clipboard-join-breaks = Line breaks between joined items
    .hint = Used when several items are pasted together.
set-clipboard-join-rule = Separator line
    .hint = A line put between joined items, after the line breaks.
    .none = None
    .dashes = Dashes ({ $mark })
    .stars = Stars ({ $mark })
set-clipboard-title-chars = Row title length
    .hint = Characters shown in a row’s title.
set-clipboard-preview-chars = Preview length
    .hint = Characters a text preview shows.
set-clipboard-thumb-px = Thumbnail size
    .hint = The size pictures are kept at for the list.

## Quick-fill.
set-quickfill-backup = Backup page
    .hint = Opens the same backup page as Quick-fill.
set-quickfill-make-chars = Made password length
    .hint = Characters in each password Quick-fill makes.
set-quickfill-check-days = Backup password check
    .hint = After these waits, Quick-fill asks if you still remember it; each right answer leads to the next wait.
set-quickfill-later-h = Remind me later after
    .hint = When you choose Later, the reminder returns after this.
set-quickfill-box-min-chars = Shortest backup password
    .hint = The fewest characters a backup password may have.
set-quickfill-tab-gap-ms = Pause between fields
    .hint = Time between filling one field and the next.
set-quickfill-max-entries = Most entries
    .hint = Saved entries Quick-fill can hold.
set-quickfill-max-fields = Most fields per entry
    .hint = Fields one entry can hold.
set-quickfill-field-chars = Longest field
    .hint = Characters one field can hold.

## Selection helper.
set-selection-on = Selection helper
    .hint = Keycaps appear beside text you select.
set-selection-keys = Keys on the strip
    .hint = Choose which keycaps the strip shows.
    .copy = { sel.copy }
    .cut = { sel.cut }
    .paste = { sel.paste }
    .translate = { sel.translate }
set-selection-caret-paste = Paste at the caret
    .hint = A Paste keycap appears where you click in text.
set-selection-caret-s = Caret Paste stays for
    .hint = Then it hides by itself.
set-selection-minimised = Also while minimised
    .hint = The strip still appears when the keyboard is a bubble.
set-selection-translate-to = Translate into
    .hint = The language Translate opens in.
set-selection-translate-site = Translate site
    .hint = Translate opens this site in your browser.

## Voice typing.
set-voice-on = Voice typing
    .hint = Speak, and { -app } types the words.
set-voice-voice-panel = Open the Voice panel
    .hint = Its own panel keeps models, device, cloud and options.
set-voice-ask-ms = Helper answer wait
    .hint = How long to wait for the voice helper to answer.
set-voice-load-s = Model load wait
    .hint = How long a voice model may take to load.
set-voice-warm-s = Warm-up wait
    .hint = How long the first run may take to warm up.
set-voice-net-wait-s = Cloud answer wait
    .hint = How long to wait for a cloud service.
set-voice-net-tries = Cloud tries
    .hint = Tries before a cloud request gives up.
set-voice-piece-s = Piece length
    .hint = A model on this PC writes long speech in pieces of this length.
set-voice-pad-ms = Padding around pieces
    .hint = Sound kept before and after each piece.
set-voice-history-join = Joiner for history items
    .hint = Put between voice texts joined from the history.
    .space = A space
    .none = None

## Snip.
set-snip-snip-panel = Open the Snip panel
    .hint = Its own panel keeps the snip settings.
set-snip-copied-days = Keep copied videos for
    .hint = A screen recording you copied but did not save is deleted after this time.
set-snip-min-free-mb = Leave free on the disk
    .hint = Recording stops before the disk is this full.
set-snip-undo-max = Editor undo steps
    .hint = How many steps Undo can go back.
set-snip-frame-min-px = Smallest region side
    .hint = A smaller region counts as a click, not a snip.

## Features and system.
set-system-sign-in = Start at sign-in
    .hint = { -app } opens by itself when you sign in to this computer.
set-system-look = Look for new versions
    .hint = Once a week, or sooner if a try fails. Downloads nothing.
set-system-look-now = Look now
    .hint = Looks once for a newer version and tells you what it found.
set-system-features = Features on or off
    .hint = Turn whole features on or off.
set-system-settings-folder = Open my settings folder
    .hint = Your settings and logs, in the file manager.
set-system-quit = Quit { -app }
    .hint = Closes the keyboard and all its panels. Open { -app } again from your apps.
set-system-about = About { -app }
    .hint = The version, the maker, the licence and the website.
set-system-maker = Made by { $maker }
    .hint = { $address }
set-system-website = Website
    .hint = { $address }
set-system-problems = Report a problem
    .hint = See the known problems or add yours, on GitHub.
set-system-licence = Licence
    .hint = Free to use, and to share unchanged. Selling it or copying its code is not allowed.
set-system-parts = Parts by others
    .hint = The software, fonts and icons that { -app } uses, with their licences.
set-system-log-level = Log detail
    .hint = How much the log records. It never holds typed text.
    .error = Error
    .warn = Warn
    .info = Info
    .debug = Debug
    .trace = Trace
set-system-log-max-mb = Log size
    .hint = Older log lines go past this size.
set-system-simple-note = Simple way notice
    .hint = Says at each start that { -app } runs without full powers, and how to add them.
