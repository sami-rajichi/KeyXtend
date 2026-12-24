//! The slips in the shipped table that a check must refuse.

/// What of the shipped table a slip changes, to what, and what the refusal says.
pub(super) const SLIPS: [(&str, &str, &str); 91] = [
    (
        "name = \"rclick-key\"",
        "name = \"rclick-failed\"",
        "ends in",
    ),
    (
        "name = \"mouse-ring\"",
        "name = \"mouse-ring-failed\"",
        "ends in",
    ),
    ("name = \"ring-half\"", "name = \"ring-failed\"", "ends in"),
    (
        "name = \"rclick-key\"",
        "name = \"keyboard\"",
        "comes twice",
    ),
    ("name = \"day\"", "name = \"Day\"", "may hold only"),
    (
        "name = \"day\"\ntheme = \"native\"",
        "name = \"day\"\ntheme = \"none\"",
        "no theme",
    ),
    (
        "wears = { theme = \"dolch\", mode = \"light\" }",
        "wears = { theme = \"dolch\", mode = \"dim\" }",
        "zoom dolch-light: no look",
    ),
    ("ink = \"legend\"", "ink = \"none\"", "no token"),
    ("font = \"latin\"", "font = \"none\"", "no font"),
    (
        "photo = \"Photo\", line =",
        "photo = \"Photo\", text =",
        "no word",
    ),
    ("{ hold = 0.35 }", "{ hold = 1.5 }", "never comes to"),
    (
        "{ mark = \"on-open\" },",
        "{ mark = \"other\" },",
        "never comes to",
    ),
    (
        "marks.open = { row = 0 }",
        "marks.open = { row = 3 }",
        "3 rows",
    ),
    (
        "marks.burst = \"burst\"",
        "marks.burst = { thing = \"folder\" }",
        "not on the desk",
    ),
    ("    \"release\",\n", "", "button down"),
    ("tries = 3", "tries = 0", "above 0"),
    ("again_ms = 350", "again_ms = 0", "above 0"),
    ("most = 256", "most = 257", "2 to 256"),
    ("settle_ms = 400", "settle_ms = 6000", "above its rest"),
    (
        "box = { fit = \"keyboard\", rim",
        "box = { fit = \"menu\", rim",
        "before its steps",
    ),
    (
        "key = { id = \"rclick\", on = true, at = [0.72",
        "key = { id = \"rclik\", on = true, at = [0.72",
        "no key \"rclik\"",
    ),
    (
        "all = [\"rclick\", \"grab\"",
        "all = [\"rclick\", \"grob\"",
        "no key \"grob\"",
    ),
    (
        "marks.rclick = { id = \"rclick\" }",
        "marks.rclick = { id = \"r-click\" }",
        "no key \"r-click\"",
    ),
    (
        "{ until = { shows = { window = \"window.settings\" } } }",
        "{ until = { shows = { window = \"window.none\" } } }",
        "no window.none",
    ),
    (
        "marks.burst = \"burst\"",
        "marks.burst = \"pointer\"",
        "not a point",
    ),
    ("note = \"One click ends this.\"", "note = \"\"", "no note"),
    ("shown = 0.8", "shown = 0.0", "above 0"),
    (
        "name = \"en\"",
        "name = \"all\"",
        "stands for every language",
    ),
    ("fade = 7", "fade = -1", "fade must not be below 0"),
    ("unseen = 2", "unseen = 8", "between 0 and shots.fade"),
    ("contrast = 4.5", "contrast = 0.5", "contrast below 1"),
    ("fade = 7", "fade = 40", "nothing of it can be read"),
    ("soft = 13", "soft = 7", "must fade over more units"),
    ("soft = 13", "soft = 60", "nothing of it can be read"),
    ("own = { fr =", "own = { xx =", "empty or off its thing"),
    (
        "\"ar evening\" =",
        "\"ar night\" =",
        "empty or off its thing",
    ),
    ("fade = 1 }", "fade = 0 }", "do not come to its width"),
    ("scale = 1.625", "scale = 1.25", "must be 1.5 or more"),
    ("scale = 1.625", "scale = 1.6", "no whole pixels"),
    ("across = 0.5", "across = 1.5", "across 0 to 1"),
    (
        "settings = 640",
        "settings = 639",
        "zoom panel: Settings is never under 640 units wide",
    ),
    (
        "name = \"ring\"\nzoom = \"ring\"",
        "name = \"ring\"\nzoom = \"rings\"",
        "scene ring: no zoom \"rings\"",
    ),
    (
        "name = \"settings\"\nzoom = \"panel\"",
        "name = \"settings\"\nzoom = \"keys\"",
        "zoom keys does not open Settings",
    ),
    (
        "marks.next = { part = \"settings.foot.next\" }",
        "marks.next = { part = \"settings.foot.nxt\" }",
        "Settings has no part \"settings.foot.nxt\"",
    ),
    (
        "marks.time = { buttons = \"settings.row.mouse.hold_ms\" }",
        "marks.time = { buttons = \"settings.row.mouse.hold\" }",
        "Settings has no part \"settings.row.mouse.hold\"",
    ),
    (
        "cuts = [\"line\"]",
        "cuts = [\"row\"]",
        "which it does not mark",
    ),
    (
        "marks.first = { shade = \"file\" }",
        "marks.first = { shade = \"folder\" }",
        "not on the desk",
    ),
    (
        "marks.first = { shade = \"file\" }",
        "marks.first = \"chosen\"",
        "no line is on the desk",
    ),
    (
        "click = { to = { part = \"settings.row.kernel.features\" }",
        "click = { to = { part = \"settings.row.kernel.sign_in\" }",
        "row kernel.sign_in would act outside the test build",
    ),
    ("{ again = 7 }", "{ again = 0 }", "cannot be done there"),
    (
        "rtl = { at = [0.28, 0.45] }",
        "rtl = { at = [1.28, 0.45] }",
        "cannot be done there",
    ),
    (
        "marks.et66 = { part = \"settings.theme.et66\" }",
        "marks.et66 = { part = \"settings.theme.et67\" }",
        "Settings has no part \"settings.theme.et67\"",
    ),
    (
        "marks.list = { parts = [\"settings.rail.look\", \"settings.rail.system\"] }",
        "marks.list = { parts = [] }",
        "it names nothing",
    ),
    (
        "{ go = { to = { act = \"settings.row.kernel.settings_folder\" }",
        "{ click = { to = { act = \"settings.row.kernel.settings_folder\" }",
        "row kernel.settings_folder would act outside the test build",
    ),
    // What a picture that serves every language may not bring along.
    (
        "about = \"The whole keyboard at rest\"",
        "once = true\nabout = \"\"",
        "mouse-keyboard: once: Keyboard holds words",
    ),
    (
        "about = \"The keyboard's lower left corner, Ctrl just turned on\"",
        "once = true\nabout = \"\"\nmarks.all = \"keyboard\"",
        "mouse-ctrl-key: once: Keyboard holds words",
    ),
    (
        "{ kind = \"file\", name = \"file\", at = [0.5, 0.5], by = [-60, 0], bare = true }",
        "{ kind = \"file\", name = \"file\", at = [0.5, 0.5], by = [-60, 0] }",
        "mouse-dropped: once: its scene lays \"file\" on the desk with its word",
    ),
    (
        "about = \"The line marked from its second word to its last letter, Grab still holding\"",
        "once = true\nabout = \"\"",
        "mouse-text: once: its scene lays \"line\" on the desk",
    ),
    (
        "about = \"The file with its menu open, the ring bursting\"",
        "once = true\nabout = \"\"",
        "mouse-menu-open: once: its scene has opened the menu",
    ),
    (
        "about = \"The row Hold time of Mouse assist\"",
        "once = true\nabout = \"\"",
        "all its pictures are taken once or none",
    ),
    ("pointer = \"beam\"", "pointer = \"hand\"", "hand"),
    // Only a key that sends nothing to the program in front may be clicked.
    (
        "{ go = { to = { id = \"c-0x002E\" }",
        "{ click = { to = { id = \"c-0x002E\" }",
        "scene resting: a click on the key c-0x002E would act outside",
    ),
    (
        "{ go = { to = { id = \"power\" }",
        "{ click = { to = { id = \"power\" }",
        "a click on the key power would act outside",
    ),
    // A panel shows what the test build's own lists hold, so a scene gives them.
    (
        "pose = { lists = \"saved\", backed = true }\n",
        "",
        "a click on the key fill would act outside",
    ),
    (
        "{ go = { to = { id = \"sc-copy\" }",
        "{ click = { to = { id = \"sc-copy\" }",
        "a click on the key sc-copy would act outside",
    ),
    (
        "{ key = { id = \"altgr\", on = true",
        "{ key = { id = \"win\", on = true",
        "a click on the key win would act outside",
    ),
    (
        "{ go = { to = { id = \"bar.corner\" }, at = [0.72, 0.68] } }, \"still\"",
        "{ go = { to = { id = \"bar.corner\" }, at = [0.72, 0.68] } }, \"press\", \"release\"",
        "a click on the key bar.corner would act outside",
    ),
    (
        "{ either = [\"bar.mode\", \"bar.mode_on\"] }",
        "{ either = [] }",
        "it names nothing",
    ),
    (
        "x = [667, 1000]",
        "x = [667, 1001]",
        "it is no part of its key",
    ),
    // What the test build hears and shows of made-up things.
    (
        "{ go = { to = { id = \"words.chip-0\" }",
        "{ click = { to = { id = \"words.chip-0\" }",
        "a click on the key words.chip-0 would act outside",
    ),
    (
        "{ click = { to = { id = \"words.menu\" }",
        "{ click = { to = { id = \"words.menu-power\" }",
        "a click on the key words.menu-power would act outside",
    ),
    (
        "{ view = \"words-next\" }",
        "{ view = \"words-last\" }",
        "scene words-next: no view \"words-last\"",
    ),
    (
        "pose = { before = \"after\" }",
        "pose = { before = \"later\" }",
        "no text Some(\"later\") to tell or to mark",
    ),
    (
        "pose = { page = { thing = \"heading\" } }",
        "pose = { page = \"unseen\" }",
        "scene scroll-page: the pad finds no page",
    ),
    (
        "marks.end = \"caret\"",
        "marks.end = \"heading\"",
        "it is not on the desk",
    ),
    (
        "{ click = { to = { foot = \"left\" }",
        "{ click = { to = { foot = \"right\" }",
        "scene shortcuts-arrange: a click on the foot's right button would keep",
    ),
    (
        "marks.keys = { tiles = 4 }",
        "marks.keys = { tiles = 0 }",
        "it names nothing",
    ),
    (
        "{ tell = { into = \"clip\", word = \"find\" } },",
        "{ tell = \"login\" },",
        "has no login to type",
    ),
    // What comes up beside the keyboard, and the page About.
    (
        "{ click = { to = \"later\"",
        "{ click = { to = \"answers\"",
        "a click on it would answer the question",
    ),
    (
        "{ go = { to = { item = 0 }",
        "{ click = { to = { item = 0 }",
        "or do what the menu's row says",
    ),
    (
        "marks.show = { item = 0 }",
        "marks.show = { item = 9 }",
        "no view shows it",
    ),
    (
        "{ go = { to = { act = \"settings.row.kernel.maker\" }",
        "{ click = { to = { act = \"settings.row.kernel.maker\" }",
        "row kernel.maker would act outside the test build",
    ),
    ("lost = 3", "lost = 0", "above 0"),
    // Dictation: its own module is off, it says something in each language, and nobody clicks in it.
    (
        "disabled = [\"voice\"]",
        "disabled = [\"snip\"]",
        "does not keep Dictation off",
    ),
    ("[said.fr]", "[said.de]", "nothing said for Dictation"),
    ("name = \"français\"", "name = \"\"", "no text for \"name\""),
    // Snip: its own module is off, it takes a part of our ground alone, and nobody clicks while the ground is frozen.
    (
        "disabled = [\"snip\"]",
        "disabled = [\"voice\"]",
        "does not keep Snip off",
    ),
    (
        "snap = { part = [275, 70, 300, 40] }\n",
        "",
        "each of them does",
    ),
    (
        "snap = { part = [275, 70, 300, 40] }",
        "snap = { part = [275, 70, 900, 40] }",
        "lies past the scene's box",
    ),
    (
        "snap = { part = [275, 70, 300, 40] }",
        "snap = { part = [275, 70, 300, 40], cover = 2 }",
        "nothing is marked",
    ),
    (
        "{ tell = { snip = \"pick\" } },",
        "{ tell = { snip = \"pick\" } }, { click = { to = \"park\", at = [0, 0] } },",
        "nothing is clicked",
    ),
];
