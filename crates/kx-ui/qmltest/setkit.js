.pragma library
.import "fixtures/settings.js" as Fix
// What the Settings row tests share: the hub's views of every page and case in each language, found by a row they
// show, and the finds over the drawn window.

// The languages the window speaks.
var langs = ["en", "fr", "ar"];

// A copy of `v`, so a test may change it.
function copy(v) {
    return JSON.parse(JSON.stringify(v));
}

// Every page of every section in language `tag`, then each case's page.
function every(tag) {
    const cases = Fix.cases[tag];
    return Fix.pages[tag].concat(Object.keys(cases).map(k => cases[k])).map(copy);
}

// Every list of rows in language `tag`, each as its first page's view with the rows of all its pages, then each case's.
function lists(tag) {
    const all = [];
    const at = v => [v.section, v.advanced, v.sub ? v.sub.id : ""].join(" ");
    for (const v of Fix.pages[tag].map(copy)) {
        const list = all.find(l => at(l) === at(v));
        if (list)
            list.rows = list.rows.concat(v.rows);
        else
            all.push(v);
    }
    const cases = Fix.cases[tag];
    return all.concat(Object.keys(cases).map(k => copy(cases[k])));
}

// List `v` as pages of `per` slots, as the hub makes them: each row takes the slots it needs in window `win`, a note its
// band's too, and About's card the first one.
function split(win, v, per) {
    const needs = win.page.needs(v.rows, per, v.rtl);
    const pg = win.sh.page;
    const share = Math.max(pg.slot_least_px + pg.slot_px[1], (win.page.room + pg.slot_px[1]) / per);
    const note = Math.ceil(win.page.band / share);
    const pages = [[]];
    let used = v.about ? 1 : 0;
    for (const r of v.rows) {
        const row = Object.assign({}, r, needs.find(n => n.key === r.key && n.owner === r.owner));
        const n = row.slots + (r.aside ? note : 0);
        if (used > 0 && used + n > per) {
            pages.push([]);
            used = 0;
        }
        pages[pages.length - 1].push(row);
        used += n;
    }
    return pages.map((rows, i) => Object.assign(copy(v), { rows: rows, page: i, pages: pages.length, about: i ? null : v.about }));
}

// Case `name`'s view in language `tag`.
function caseView(tag, name) {
    return copy(Fix.cases[tag][name]);
}

// The first page in language `tag` that shows row `key`, on the Advanced page when `advanced`.
function showing(tag, key, advanced) {
    const hit = Fix.pages[tag].find(v => !!v.advanced === !!advanced && v.rows.some(r => r.key === key));
    return hit ? copy(hit) : null;
}

// Page `n` of the About page in language `tag`.
function about(tag, n) {
    const hit = Fix.pages[tag].find(v => !!v.sub && v.sub.id === "about" && v.page === n);
    return hit ? copy(hit) : null;
}

// Row `key` of view `v`.
function row(v, key) {
    return v.rows.find(r => r.key === key);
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

// The shown texts under `item` that say `said`.
function texts(item, said) {
    return all(item, o => o.visible && o.font !== undefined && o.text === said);
}

// `item`'s opacity as drawn, its parents' included.
function shade(item) {
    let s = 1;
    for (let at = item; at; at = at.parent)
        s *= at.opacity;
    return s;
}

// `o`'s box in window `win`.
function box(win, o) {
    const at = o.mapToItem(win.contentItem, 0, 0);
    return { x: at.x, y: at.y, w: o.width, h: o.height };
}

// An act as the stand-in records it, and the last one it recorded.
function said(kind, owner, key, arg) {
    return [kind, owner, key, arg].join(" ");
}
function last(settings) {
    return settings.calls[settings.calls.length - 1];
}

// The first page in language `tag` with more than one page, and its next page.
function paged(tag) {
    const all = Fix.pages[tag];
    const at = all.findIndex(v => v.pages > 1 && v.page === 0);
    return [copy(all[at]), copy(all[at + 1])];
}
