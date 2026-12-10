// The look's icon lookups the windows share: a "group.id" key in its icon table, and the light or dark button's icon.
.pragma library

// Icon key `path`, such as `keys.bksp`, in `icons`, the look's icon table; empty when it names no icon file.
function of(icons, path) {
    const found = path ? path.split(".").reduce((o, k) => o ? o[k] : "", icons) : "";
    return typeof found === "string" ? found : "";
}

// The light or dark button's icon in `[bar]`, which shows what a click gives.
function mode(dark) {
    return dark ? "mode_on" : "mode";
}
