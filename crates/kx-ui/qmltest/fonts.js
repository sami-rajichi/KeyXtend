.pragma library
// The one rule for a test that needs a font a system ships: on a system without it, such as a CI image, the test skips
// and names the font, so it never passes unseen. It also says which font engine draws the text.
.import "fixtures/assets.js" as Assets

// The systems where every Qt platform draws text with FreeType, through fontconfig.
const FREETYPE_OS = ["linux", "unix"];
// Apple's systems, where even the offscreen platform draws text with Core Text.
const CORE_TEXT_OS = ["osx", "ios"];
// Qt's platform with no display, which draws text with FreeType on Windows too.
const OFFSCREEN = "offscreen";

// True when FreeType draws the text, which rounds each glyph's ink out to whole pixels; `os` and `plugin` default to
// Qt's own system and platform plugin.
function freetype(os, plugin) {
    const system = os || Qt.platform.os;
    const offscreen = (plugin || Qt.platform.pluginName) === OFFSCREEN;
    return FREETYPE_OS.indexOf(system) >= 0 || (offscreen && !coreText(system));
}

// True when Core Text draws the text, whose soft edge may take a pixel more; `os` defaults to Qt's own system.
function coreText(os) {
    return CORE_TEXT_OS.indexOf(os || Qt.platform.os) >= 0;
}

// Calls `skip` with the reason when Qt's families (`have`, or Qt's own list) lack a system family that `families`
// names; a missing bundled family never skips, so a broken bundle still fails.
function need(families, skip, have) {
    const known = have || Qt.fontFamilies();
    const gone = families.filter(f => Assets.system.indexOf(f) >= 0 && known.indexOf(f) < 0);
    if (gone.length > 0)
        skip("this system lacks " + gone.join(", ") + ", a system font the look names");
}
