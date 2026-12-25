// Quit on Features and system (P15): one click on its row asks the hub's one quit path once with no question first,
// readers hear it as one button named in EN, FR and AR, every theme draws its keycap, and a section a newer version
// saved still quits while its other rows read only.
import QtQuick
import QtTest
import "fixtures/settings.js" as Fix
import "setkit.js" as Kit
import "../../kx-theme/fixtures/look-native-light.js" as N
import "../../kx-theme/fixtures/look-native-dark.js" as ND
import "../../kx-theme/fixtures/look-native-light-contrast.js" as H
import "../../kx-theme/fixtures/look-et66-light.js" as E
import "../../kx-theme/fixtures/look-et66-dark.js" as ED
import "../../kx-theme/fixtures/look-dolch-light.js" as D
import "../../kx-theme/fixtures/look-dolch-dark.js" as DD

Item {
    id: root
    width: 200
    height: 100

    SetCase {
        name: "settings_quit"
        host: root

        // The Quit row's key, as the kernel's page names it.
        readonly property string key: "quit"

        // The page in language `tag` that shows Quit, shown in `win`, and its row.
        function page(win, tag) {
            const v = Kit.showing(tag, key, false);
            verify(v, tag + ": a main page shows Quit");
            show(win, v);
            return [v, Kit.row(v, key)];
        }
        // The act a click on row `r` asks.
        function press(r) {
            return Kit.said(Fix.acts.press, r.owner, r.key, 0);
        }

        // Edge 5: the first click asks, as the tray's Quit does, and nothing else shows between.
        function test_one_click_asks_the_hub_once() {
            const [win, settings] = opened("en");
            const [, r] = page(win, "en");
            compare([r.kind, r.action, r.readOnly, r.live], [names.kinds.button, key, false, true]);
            const n = settings.calls.length;
            mouseClick(control(win, r.label, Accessible.Button));
            compare(settings.calls.slice(n), [press(r)], "one ask, no question first");
        }

        function test_readers_hear_one_named_button_data() {
            return Kit.langs.map(t => ({ tag: t }));
        }
        // Edge 2: the row is one button named and described in its language; its keycap is not heard twice.
        function test_readers_hear_one_named_button(data) {
            const [win] = opened(data.tag);
            const [, r] = page(win, data.tag);
            verify(r.label !== "" && r.label !== key && r.hint !== "", r.label);
            const b = control(win, r.label, Accessible.Button);
            compare(b.Accessible.description, r.hint);
            compare(Kit.all(b, o => o !== b && heard(o)).length, 0, "the keycap is skipped");
            const others = Kit.langs.filter(t => t !== data.tag).map(t => Kit.row(Kit.showing(t, key, false), key).label);
            verify(others.indexOf(r.label) < 0, "its own words");
            const words = Kit.texts(win.page, r.label)[0];
            compare(words.horizontalAlignment, data.tag === "ar" ? Text.AlignRight : Text.AlignLeft);
        }

        function test_every_theme_draws_its_keycap_data() {
            return [N, ND, H, E, ED, D, DD].map(l => ({ tag: l.lk.look.id + (l.lk.dark ? " dark" : " light") + (l.lk.contrast ? " contrast" : ""), lk: l.lk }));
        }
        // Each theme's power icon draws in the keycap.
        function test_every_theme_draws_its_keycap(data) {
            const [win] = opened("en", data.lk);
            const [, r] = page(win, "en");
            const want = data.lk.icons.settings.acts[r.action];
            verify(!!want, "a token for " + r.action);
            const drawn = Kit.all(win.page, o => o.visible && o.icon === want && o.status !== undefined);
            compare(drawn.length, 1, want);
            tryCompare(drawn[0], "status", Image.Ready);
        }

        // The page that shows row `k`, shown in `win` as a newer version's section, and its row.
        function newer(win, k) {
            const v = Kit.showing("en", k, false);
            const r = Kit.row(v, k);
            v.readOnly = true;
            v.rows.filter(o => o.owner === r.owner && o.key !== key).forEach(o => o.readOnly = true);
            show(win, v);
            return r;
        }
        // Edge 3: a newer version's section reads only, as the hub marks it (tests/hub/settings/quit.rs), yet Quit still
        // asks, as it changes no setting, on whichever page it sits.
        function test_a_newer_section_still_quits() {
            const [win, settings] = opened("en");
            const folder = newer(win, "settings_folder");
            dead(settings, control(win, folder.label, Accessible.Button), folder.key);
            const r = newer(win, key);
            verify(!r.readOnly);
            const n = settings.calls.length;
            mouseClick(control(win, r.label, Accessible.Button));
            compare(settings.calls.slice(n), [press(r)]);
        }
    }
}
