// Finds how many slots the rows of a list need (ADR-0119): it lays each one out as the page would draw it, without ever
// showing it, as only the window knows how wide a word is in the look's fonts. A row drawn as cards has its own slots.
import QtQuick

SetRow {
    id: g

    // The most slots a row may take, a page's, and the height of the tallest note under a row of the list.
    property int per: 1
    property real note: 0

    // The rows of `rows` whose words one slot cuts, each with the slots that hold them whole and whether its control goes
    // under them. A row is held to its hint and to what it says now in its place, so a click never makes it grow.
    function needs(rows) {
        const all = [];
        g.note = rows.filter(r => !!r.aside).reduce((most, r) => Math.max(most, high(r)), 0);
        for (const r of rows.filter(r => r.style !== styles.cards && r.style !== styles.keys)) {
            const hinted = need(Object.assign({}, r, { note: null, reason: null }));
            const now = r.note || r.reason ? need(r) : null;
            const most = now && (!hinted || now.slots > hinted.slots) ? now : hinted;
            if (most)
                all.push(most);
        }
        g.row = null;
        return all;
    }
    // What row `r` needs; null when its own slots hold it.
    function need(r) {
        lay(r, 1, false);
        if (g.fitting || g.per < 2)
            return null;
        // Where its control leaves the words less than half of the row, it goes under them.
        const under = !g.whole && g.words.width < g.width / 2;
        let n = 1;
        do
            lay(r, ++n, under);
        while (!g.fitting && n < g.per);
        return { owner: r.owner, key: r.key, slots: n, under: under };
    }
    // How high the note under row `r` is.
    function high(r) {
        lay(r, r.slots, false);
        return g.noted;
    }
    // Lays row `r` out in `n` slots, its control `under` its words.
    function lay(r, n, under) {
        g.row = Object.assign({}, r, { slots: n, under: under });
        settle(g);
    }
    // Lays out every row and column in `item`, the inner ones first; else they wait for the next frame.
    function settle(item) {
        for (let i = 0; i < item.children.length; i++)
            settle(item.children[i]);
        if (item.forceLayout)
            item.forceLayout();
    }

    row: null
    ar: false
    slot: 0
    height: slot + band
}
