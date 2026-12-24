// The names the Settings window's clicks and rows use, held once in QML: tst_settings_window checks the clicks against
// the hub's (`kx_ui::settings_acts`), and tst_settings_rows the kinds and styles against every row the hub writes.
import QtQuick

QtObject {
    // Each `Settings.act` kind.
    readonly property var acts: ({
            section: "section",
            advanced: "advanced",
            back: "back",
            page: "page",
            open: "open",
            step: "step",
            flip: "flip",
            pick: "pick",
            tick: "tick",
            toggle: "toggle",
            press: "press",
            feature: "feature",
            retry: "retry",
            tile: "tile",
            clear: "clear",
            save: "save",
            part: "part",
            add: "add",
            app: "app",
            remove: "remove",
            type: "type",
            lang: "lang"
        })
    // The sub-pages drawn as lists, as the hub names them.
    readonly property var subs: ({
            apps: "apps",
            endings: "endings",
            features: "features",
            translate: "translate"
        })
    // Each row kind, as the page files spell it.
    readonly property var kinds: ({
            switch: "switch",
            number: "number",
            choice: "choice",
            chips: "chips",
            toggles: "toggles",
            list: "list",
            button: "button",
            page: "page",
            text: "text"
        })
    // Each way a switch or a choice draws its value.
    readonly property var styles: ({
            chevrons: "chevrons",
            segments: "segments",
            keys: "keys",
            cards: "cards",
            chord: "chord"
        })
    // The kinds whose row is one button: it opens a list or a sub-page, or does an act.
    readonly property var opens: [kinds.list, kinds.page, kinds.button]
    // The keys that bring up the click-only note, as Settings works by clicking only: the ones that move, act or close
    // in a window driven by keys.
    readonly property var keys: [Qt.Key_Left, Qt.Key_Right, Qt.Key_Up, Qt.Key_Down, Qt.Key_Return, Qt.Key_Enter,
        Qt.Key_Escape, Qt.Key_Tab, Qt.Key_Backtab, Qt.Key_PageUp, Qt.Key_PageDown, Qt.Key_Home, Qt.Key_End]
    // The UI Automation ids' groups and the header's and pager's parts, which the gates find in any language
    // (kx-gates-p13.toml); an id is its group, a dot and its part, as `res.uid` joins them. A row's part is its owner
    // and key, or a feature's sub-page and id, a footer action's and Advanced's its act, a typed line's field's its
    // sub-page.
    readonly property var ids: ({
            rail: "settings.rail",
            theme: "settings.theme",
            row: "settings.row",
            foot: "settings.foot",
            field: "settings.field",
            head: "settings.head",
            grip: "grip",
            minimise: "minimise",
            close: "close",
            previous: "previous",
            next: "next"
        })
    // Each theme's caps, as the look names them: flat (Native, and every theme in high contrast), convex (ET66) and
    // sculpted (Dolch), which pick a switch's and a choice's look.
    readonly property var caps: ({
            flat: "flat",
            convex: "convex",
            skirt: "skirt"
        })

    // Native's own look, flat caps outside high contrast: its sunken selector and its lit section's ring.
    function fluent(lk) {
        return lk.look.cap.kind === caps.flat && !lk.contrast;
    }
}
