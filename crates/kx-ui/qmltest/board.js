.pragma library
.import "fixtures/assets.js" as Assets
// The shared item search, the window's tooltip, what the keyboard window hands its keys for a look and a UI language,
// and the bundled fonts, for kbwin.js and the tests that import this file, so their copies cannot drift.

// Every item under `item` for which `ok` holds.
function all(item, ok, found) {
    found = found || [];
    if (ok(item))
        found.push(item);
    for (let i = 0; i < item.children.length; i++)
        all(item.children[i], ok, found);
    return found;
}

// Sets how long each press watch under `item` waits for a double click's second press, in ms.
function waits(item, ms) {
    all(item, o => o.doubleMs !== undefined).forEach(w => w.doubleMs = ms);
}

// Every press under `item` stands alone, however fast a test runs them.
function apart(item) {
    waits(item, 0);
}

// Every press under `item` falls inside the wait, however slow a test runs them.
function doubled(item) {
    waits(item, 2147483647);
}

// The tooltip window that window `win` owns, made by its loader.
function tipOf(win) {
    return [...win.data].map(o => o && o.item !== undefined ? o.item : o).find(o => o && o.hint && o.ms !== undefined);
}

// The space bar's text as the hub joins `parts`: each layout after the language through `lang.space` in `texts`,
// whose variables the texts test leaves as Fluent shows them, as `{$name}`.
function spaceOf(texts) {
    const at = name => "{$" + name + "}";
    const join = (lang, layout) => texts["lang.space"].replace(at("lang"), lang).replace(at("layout"), layout);
    return parts => parts.length === 0 ? "" : parts.slice(1).reduce(join, parts[0]);
}

// Whether `text` holds a letter of kx-module-api's `ARABIC_BLOCKS`, which the texts test writes into assets.js, as the
// hub picks a space bar piece's Arabic font.
function arabic(text) {
    const within = c => Assets.arabic.some(b => c.codePointAt(0) >= b[0] && c.codePointAt(0) <= b[1]);
    return Array.from(text).some(within);
}

// The space bar's pieces as the hub gives them in UI language `ui` (a ui-*.js fixture): each part, with what
// `lang.space` holds between its variables between two parts, read the UI's way.
function spaceViewOf(ui) {
    const [lang, layout] = ["{$lang}", "{$layout}"];
    const pattern = ui.texts["lang.space"];
    const joiner = pattern.slice(pattern.indexOf(lang) + lang.length, pattern.indexOf(layout));
    const piece = text => ({ text: text, ar: arabic(text) });
    const pieces = parts => parts.reduce((all, p, i) => all.concat(i === 0 ? [piece(p)] : [piece(joiner), piece(p)]), []);
    return parts => ({ rtl: ui.lang.rtl, pieces: pieces(parts) });
}

// Fonts, icons and texts for look `lk` in UI language `ui` (a ui-*.js fixture), as the keyboard window picks them:
// each family the first Qt has, else the last, and the UI font by the language's direction.
function resOf(lk, ui) {
    const have = Qt.fontFamilies();
    const pick = list => list.find(f => have.indexOf(f) >= 0) || list[list.length - 1];
    const [latin, arabic] = [pick(lk.look.latin_fonts), pick(lk.look.arabic_fonts)];
    return {
        fam: { latin: latin, arabic: arabic, mark: pick(lk.look.mark_fonts), ui: ui.lang.rtl ? arabic : latin },
        icons: Assets.assets.icons,
        ext: Assets.assets.ext,
        art: Assets.assets.art,
        tr: k => ui.texts[k] !== undefined ? ui.texts[k] : k,
        pageOf: pageOf(ui.texts),
        bar: id => id,
        dpad: id => id,
        uid: (group, id) => group + "." + id,
        space: spaceOf(ui.texts),
        spaceView: spaceViewOf(ui),
        noteTip: (name, note) => name + "\n" + note
    };
}

// A pager's number in the fixture's texts, whose `page.of` shows its variables as `{$name}`.
function pageOf(texts) {
    return (at, count) => texts["page.of"].replace("{$at}", at).replace("{$count}", count);
}

// Loads every bundled font, from where the texts test lays them out, under `parent`; see `loaded`.
function loadFonts(parent) {
    const qml = "import QtQuick\nFontLoader { readonly property bool ready: status === FontLoader.Ready }";
    return Assets.assets.fonts.map(f => {
        const loader = Qt.createQmlObject(qml, parent, "board.js");
        loader.source = Qt.resolvedUrl(Assets.root + "/" + f);
        return loader;
    });
}

// Whether every font `loadFonts` gave is ready.
function loaded(fonts) {
    return fonts.every(f => f.ready);
}

// A picture of `item` in device pixels, taken by test case `t` in a window of scale `ratio`. Where the window's grab
// does not carry its scale, as offscreen's software backend, QtTest cuts the item's box in Qt units out of the device
// pixels, so a bare item over the device box cuts the right part instead.
function grab(t, item, ratio) {
    const shot = t.grabImage(item);
    const at = item.mapToItem(null, 0, 0);
    const span = (from, size) => Math.ceil(from + size) - Math.floor(from);
    if (ratio === 1 || shot.width !== span(at.x, item.width) || shot.height !== span(at.y, item.height))
        return shot;
    let top = item;
    while (top.parent)
        top = top.parent;
    const box = Qt.createQmlObject("import QtQuick\nItem {}", top, "board.js");
    [box.x, box.y, box.width, box.height] = [at.x * ratio, at.y * ratio, item.width * ratio, item.height * ratio];
    const whole = t.grabImage(box);
    box.destroy();
    return whole;
}

// The pixels of `shot` inside `box` (device px) that differ from `bare` by half the strongest difference or more, so
// faint edges count as blank.
function ink(shot, bare, box) {
    const px = [];
    for (let y = box[1]; y < box[3]; y++)
        for (let x = box[0]; x < box[2]; x++) {
            const p = shot.pixel(x, y), q = bare.pixel(x, y);
            px.push([x, y, Math.abs(p.r - q.r) + Math.abs(p.g - q.g) + Math.abs(p.b - q.b)]);
        }
    const most = Math.max(...px.map(p => p[2]));
    return px.filter(p => p[2] > 0 && p[2] >= most / 2);
}

// Where line `l` of `key` may draw on its board, in device px at `k` per px: its box, one font size wider all round
// for marks and overhangs, inside the key so a neighbour's ink stays out.
function inkBox(key, l, k) {
    const m = l.font.pixelSize;
    const r = l.mapToItem(key.parent, -m, -m, l.width + 2 * m, l.height + 2 * m);
    const clamp = (v, lo, hi) => Math.round(Math.max(lo, Math.min(hi, v)) * k);
    const [x1, y1] = [key.x + key.width, key.y + key.height];
    const [w, h] = [r.x + r.width, r.y + r.height];
    return [clamp(r.x, key.x, x1), clamp(r.y, key.y, y1), clamp(w, key.x, x1), clamp(h, key.y, y1)];
}
