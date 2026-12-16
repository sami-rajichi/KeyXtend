// Every key label in each theme, language and size, on the usual board, the shortcuts layer's F-key page and each
// system's bottom row: set in the theme's font and inside its cap, as the keyboard window lays it out over stand-in
// bridges fed from the face's golden files, the hub's texts and the real look; and each theme's font metrics.
import QtQuick
import QtTest
import "../qml"
import "fixtures/face.js" as Face
import "fixtures/ui-en.js" as En
import "fixtures/ui-fr.js" as Fr
import "fixtures/ui-ar.js" as Ar
import "fixtures/hosts.js" as Hosts
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-dolch-light.js" as D
import "pointer.js" as Pointer
import "fonts.js" as Fonts
import "fixtures/assets.js" as Assets
import "../qml/icons.js" as Icons

Item {
    id: root
    width: 200
    height: 100

    // Measures a theme's Latin font, as the drawn check's metrics must match it, and a label's own advance.
    FontMetrics { id: fm }
    FontMetrics { id: labelFm }

    Component { id: uiC; FakeUi {} }
    Component { id: kbC; FakeKeyboard {} }
    Component { id: winC; KbWindow {} }

    TestCase {
        name: "fit"
        when: windowShown

        // Any warning fails the test, so the run stays clean.
        function init() {
            failOnWarning(/./);
        }
        // A keyboard window over fresh stand-ins, laid out and not shown; the real pointer passes through it.
        function make(props, kbProps) {
            const ui = createTemporaryObject(uiC, root, props || {});
            const kb = createTemporaryObject(kbC, root, kbProps || {});
            const win = createTemporaryObject(winC, root, { ui: ui, keyboard: kb });
            verify(win, "the window is made");
            Pointer.through([win]);
            return win;
        }
        // Every item under `item` for which `ok` holds.
        function all(item, ok, found) {
            found = found || [];
            if (ok(item))
                found.push(item);
            for (let i = 0; i < item.children.length; i++)
                all(item.children[i], ok, found);
            return found;
        }
        // Board `b` at `size`, off preset: the module scales every box by the size (kx-mod-keyboard geom.rs).
        function scaled(size, b) {
            const box = r => Object.assign({}, r, { x: r.x * size, y: r.y * size, w: r.w * size, h: r.h * size });
            return Object.assign({}, b, { size: size, preset: null, plate: box(b.plate), bar: box(b.bar), dpad: box(b.dpad), keys: b.keys.map(box) });
        }

        // One row per theme, so a theme whose Windows font this system lacks skips alone (fonts.js).
        function test_every_label_fits_its_face_in_each_language_and_size_data() {
            return [N, E, D].map(t => ({ tag: t.lk.look.id, lk: t.lk }));
        }
        // The board this system shows, in its own words; macOS's own words that do not fit are expected failures.
        function test_every_label_fits_its_face_in_each_language_and_size(row) {
            Fonts.need([row.lk.look.latin_fonts[0]], skip);
            // Every step from the smallest size to the largest, and each preset, which may sit off the steps.
            const steps = Math.round((Face.sizeMax - Face.sizeMin) / Face.sizeStep);
            const grid = Array.from({ length: steps + 1 }, (_, i) => Face.sizeMin + i * Face.sizeStep);
            const sizes = [...new Set(grid.concat(Face.board.presets))];
            let off = [];
            for (const t of [En, Fr, Ar])
                for (const page of [null, "layer-3"])
                    off = off.concat(labelsFit(row.lk, t, sizes, page, N.host).misfits);
            report(row.tag, off);
        }
        // Each system's bottom row in each theme (ADR-0078): its system key draws the look's icon for it, or its word,
        // and every label fits at the smallest size in each language. A look in system fonts (Native, ADR-0079) draws
        // another system's in that system's own fonts, so its row is checked there alone.
        function test_each_systems_bottom_row_fits_at_the_smallest_size_data() {
            const looks = test_every_label_fits_its_face_in_each_language_and_size_data();
            const own = r => Assets.system.indexOf(r.lk.look.latin_fonts[0]) >= 0;
            const on = r => Object.keys(Hosts.icons).filter(h => !own(r) || h === N.host)
                .map(h => Object.assign({}, r, { tag: r.tag + " " + h, host: h }));
            return looks.reduce((rows, r) => rows.concat(on(r)), []);
        }
        function test_each_systems_bottom_row_fits_at_the_smallest_size(row) {
            Fonts.need([row.lk.look.latin_fonts[0]], skip);
            const file = Icons.of(row.lk.icons, Hosts.icons[row.host]);
            let off = [];
            for (const t of [En, Fr, Ar]) {
                const fit = labelsFit(row.lk, t, [Face.sizeMin], null, row.host);
                const key = all(fit.win.contentItem, o => o.kv !== undefined && o.kv.id === Hosts.system)[0];
                const word = file ? "" : Hosts.texts[t.lang.tag][row.host][key.kv.label];
                compare([key.icon, key.label], [file, word], t.lang.tag + " " + row.host + ": the drawing or the word");
                off = off.concat(fit.misfits);
            }
            report(row.tag, off);
        }
        // Fails on any misfit but macOS's own words, which are expected failures, reported and kept as written
        // (docs/items/P15.md), so the log names them on every run.
        function report(tag, misfits) {
            const [mac, other] = [misfits.filter(m => m.mac), misfits.filter(m => !m.mac)];
            verify(other.length === 0, other.map(m => m.text).join("; "));
            if (mac.length > 0)
                expectFail(tag, "reported, kept as written: " + mac.map(m => m.text).join("; "));
            verify(mac.length === 0, "macOS's own words fit");
        }
        // The drawn check places each legend by its theme's font metrics (kx-theme look.rs), so they are the font's own.
        function test_the_drawn_checks_font_metrics_are_the_fonts_own_data() {
            return test_every_label_fits_its_face_in_each_language_and_size_data();
        }
        function test_the_drawn_checks_font_metrics_are_the_fonts_own(row) {
            // A large size, so FreeType's whole-pixel rounding is a small share; a capital H's top is the cap height.
            const px = 1000;
            const font = row.lk.look.latin_fonts[0];
            Fonts.need([font], skip);
            make({ look: row.lk });
            tryVerify(() => Qt.fontFamilies().indexOf(font) >= 0, 5000, font + " loads");
            fm.font.family = font;
            fm.font.pixelSize = px;
            const got = [fm.ascent, fm.descent, -fm.tightBoundingRect("H").y];
            const names = ["ascent", "descent", "cap height"];
            row.lk.look.font_metrics.forEach((m, i) => fuzzyCompare(got[i] / px, m, 0.005, font + " " + names[i]));
        }
        // Where a label may run on cap `k`, left and right: the face the owner sees less the padding, or a sculpted
        // top plus what may spill onto the skirt.
        function room(k, lk, size) {
            const faces = all(k, o => o.base !== undefined && o.g !== undefined && o.visible);
            const face = faces[faces.length - 1];
            const left = face.mapToItem(k, 0, 0).x;
            const cap = lk.look.cap;
            const more = cap.kind === "skirt" ? cap.label_spill_px * size : -lk.shape.legend.label_pad_px * size;
            return [left - more, left + face.width + more];
        }
        // Each label in look `lk` and texts `t`, at every size in `sizes`, is set in the theme's font; one hidden window
        // takes each size in turn, and the keyboard moves the same keys. With `page`, it shows that page of the shortcuts
        // layer, else system `host`'s board; either way in `host`'s own words. Returns the window and each label that does
        // not fit, marked when it is one of macOS's own words.
        function labelsFit(lk, t, sizes, page, host) {
            const own = Hosts.texts[t.lang.tag][host];
            const icon = k => k.id === Hosts.system ? Object.assign({}, k, { icon: Hosts.icons[host] }) : k;
            const board = page ? Face.layers[page] : Object.assign({}, Face.board, { keys: Face.board.keys.map(icon) });
            const kb = page ? { board: board, state: Face.states[page] } : { board: board };
            const win = make({ settings: t.settings, lang: t.lang, texts: Object.assign({}, t.texts, own), look: lk }, kb);
            const font = lk.look.latin_fonts[0];
            const where = font + " " + t.lang.tag + " " + host + " " + (page ? page + " " : "");
            const keys = all(win.contentItem, o => o.kv !== undefined && o.later !== undefined && o.label.length > 0);
            verify(keys.length > 0, where + "labels");
            verify(!page || keys.some(k => k.kv.side), where + "the layer's F keys among them");
            const labels = keys.map(k => all(k, o => o.text === k.label && o.fontInfo !== undefined && o.visible)[0]);
            tryVerify(() => labels.every(l => l.fontInfo.family === font), 5000, where + "in " + labels[0].fontInfo.family);
            const misfits = [];
            for (const size of sizes) {
                win.board = scaled(size, board);
                keys.forEach((k, i) => {
                    const why = misfit(k, labels[i], lk, size, t !== Fr);
                    const text = where + size.toFixed(2) + ": " + k.label + " " + why;
                    if (why)
                        misfits.push({ mac: host === "macos" && k.kv.label in own, text: text });
                });
            }
            return { win: win, misfits: misfits };
        }
        // Why label `l` does not fit cap `k`'s room, give or take float rounding: off the room, below the smallest size,
        // or, when `p1`, not at its set size; empty when it fits.
        function misfit(k, l, lk, size, p1) {
            const slack = 0.01;
            // A row lays out once a frame; the window is hidden, so any row around the label lays out now.
            for (let p = l.parent; p && p !== k; p = p.parent)
                if (typeof p.forceLayout === "function")
                    p.forceLayout();
            const [lo, hi] = room(k, lk, size);
            const left = l.mapToItem(k, (l.width - l.contentWidth) / 2, 0).x;
            if (left < lo - slack || left + l.contentWidth > hi + slack)
                return "off by " + [lo - left, left + l.contentWidth - hi];
            if (l.fontInfo.pixelSize < lk.shape.legend.label_min_px)
                return "below the smallest size";
            return p1 ? shrunk(l, slack) : "";
        }
        // Why label `l` does not keep its set size, or empty. FreeType rounds each glyph's ink out to whole pixels, so
        // where it draws (fonts.js) Qt can fit a label a pixel smaller than another engine does; there its advance counts.
        function shrunk(l, slack) {
            if (!Fonts.freetype())
                return l.fontInfo.pixelSize === l.font.pixelSize ? "" : "not at the P1 size: " + l.fontInfo.pixelSize;
            labelFm.font = l.font;
            const wide = labelFm.advanceWidth(l.text);
            return wide <= l.width + slack ? "" : "not at the P1 size: " + wide + " in " + l.width;
        }
    }
}
