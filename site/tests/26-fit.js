// All of it fits its window, and all one clicks is large enough and stands apart.

// What one can click now, with its box in pixels.
const targets = () => [...document.querySelectorAll("nav a[data-cap], .now a, .now button")]
  .filter((one) => one.checkVisibility() && one.getBoundingClientRect().width > 0)
  .map((one) => ({ one, name: one.dataset.do ?? one.dataset.key ?? one.dataset.cap ?? one.getAttribute("href"), box: clickBox(one) }));

// The box that takes a click for `one`: its own, or the larger one around a name in a text.
function clickBox(one) {
  const box = one.getBoundingClientRect();
  if (!one.matches(".way, .card p > a, .terms > a")) return box;
  const [wide, high] = ["width", "height"].map((size) => parseFloat(getComputedStyle(one, "::after")[size]));
  return new DOMRect((box.left + box.right - wide) / 2, (box.top + box.bottom - high) / 2, wide, high);
}

// Every line of `box` as it stands, in units of the room.
function linesIn(box, u) {
  const walk = document.createTreeWalker(box, NodeFilter.SHOW_TEXT);
  const all = [];
  for (let node = walk.nextNode(); node; node = walk.nextNode()) {
    // The numbers on a picture may stand a little over its edge, and of a command a card shows the beginning alone.
    if (node.parentElement.getClientRects().length > 0 && !node.parentElement.matches(".spot, .card code")) all.push(...linesOf(node));
  }
  return inUnits(all, u);
}

const inUnits = (boxes, u) => boxes.map(({ words, left, right, top, bottom }) => ({ words, left: left / u, right: right / u, top: top / u, bottom: bottom / u }));

// The lines and the pictures of the page `page` that do not lie whole between the margins of its own side. What a page has
// no room for goes into a column beside it, where nobody sees it.
function lostOf(page) {
  const { layout, room } = Book.reader.scene;
  const { wide, high } = LOOK.page;
  const [fold, edge] = LOOK.margins;
  const [from, to] = inUnits([page.getBoundingClientRect()], room.u).map((box) => [box.left - 1, box.right + 1])[0];
  const sides = [[layout.fold - wide + edge, layout.fold - fold], [layout.fold + fold, layout.fold + wide - edge]].filter(([left, right]) => left >= from && right <= to);
  const pictures = [...page.querySelectorAll(".shot")].map((one) => ({ words: "a picture", ...one.getBoundingClientRect().toJSON() })).filter(({ width }) => width > 0);
  return [...linesIn(page, room.u), ...inUnits(pictures, room.u)]
    .filter(({ left, right, top, bottom }) => !sides.some((side) => left >= side[0] - 1 && right <= side[1] + 1) || top < layout.top || bottom > layout.top + high)
    .map(({ words, left, right, bottom }) => `“${words}” from ${left.toFixed(0)} to ${right.toFixed(0)}, down to ${bottom.toFixed(0)}`);
}

// Fails unless every page of every language is whole at every place, in a window of this `size`; names each that is not.
async function allWhole({ size, evening = false, also = () => {} } = {}) {
  const cut = new Map();
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title`, size, evening });
    const { scene } = Book.reader;
    scene.places.forEach((place, n) => {
      scene.show({ kind: "open", at: n });
      for (const [name, page] of Object.entries(scene.pages.all)) {
        const lost = page.hidden ? [] : lostOf(page);
        if (lost.length > 0) cut.set(`${lang}-${name}`, `${lang}-${name} loses ${lost.length}, first ${lost[0]}`);
      }
      also(lang, n, place);
    });
  }
  holds(cut.size === 0, [...cut.values()].join("; "));
}

test("nothing scrolls and no word or picture is cut off, at any place in any language", SIZES, async () => {
  await allWhole({ also: (lang, n, place) => {
    const { scrollWidth, scrollHeight } = document.documentElement;
    holds(scrollWidth <= innerWidth && scrollHeight <= innerHeight, `${lang}, place ${n} scrolls`);
    noneTouch(place);
  } });
});

for (const size of MORE_SIZES) {
  test(`no word or picture is cut off in a window of ${size.join(" x ")} either`, ownRooms("fit", ["wide"]), () => allWhole({ size }));
}

test("in the evening no word or picture is cut off either", ownRooms("dusk", EVERY), () => allWhole({ evening: true }));

test("the cards lie in the window with every word on them, in any language", SIZES, async () => {
  // The line for a phone is the longest that a card may have on top.
  const all = Book.langs.flatMap((lang) => [`#${lang}`, `#${lang}-start`]).flatMap((at) => ["Windows NT 10.0", "Android"].map((userAgent) => [at, userAgent]));
  for (const [at, userAgent] of all) await asBrowser({ userAgent }, async () => {
    await opened({ at });
    const { room } = Book.reader.scene;
    for (const key of ["windows", "linux"]) {
      takeCard(key);
      const card = document.querySelector(`.now [data-card=${key}]`);
      const [box] = inUnits([card.getBoundingClientRect()], room.u);
      holds(box.left >= 0 && box.top >= 0 && box.right <= room.wide && box.bottom <= room.high, `${at}: the card of ${key} leaves the window`);
      for (const line of linesIn(card, room.u)) {
        const inside = line.left > box.left + 8 && line.right < box.right - 8 && line.top > box.top + 8 && line.bottom < box.bottom - 8;
        holds(inside, `${at}: “${line.words}” leaves its card`);
      }
    }
  });
});

// How far the names over a picture stay from every other text, in units.
const NAMES_APART = 6;

// The texts and pictures of a page do not lie on each other.
function noneTouch(place) {
  const { u } = Book.reader.scene.room;
  for (const name of new Set([...place.start.names, ...place.end.names])) {
    const found = Book.reader.scene.pages.all[name].querySelectorAll("h1, h2, h3, .lead, .maker, .folio, li span:not(.no), .no, .flow p, .steps li, .shot, .tag > .way, .title > img, dt, dd");
    const texts = [...found].map((one) => ({ one, box: one.getBoundingClientRect() })).filter(({ box }) => box.width > 0);
    texts.forEach((a, n) => {
      for (const b of texts.slice(n + 1)) {
        if (b.one.contains(a.one) || a.one.contains(b.one)) continue;
        const least = [a, b].some(({ one }) => one.matches(".tag > .way")) ? NAMES_APART * u : -1;
        holds(gapOf(a.box, b.box) > least, `“${a.one.textContent}” is ${gapOf(a.box, b.box).toFixed(1)} from “${b.one.textContent}”`);
      }
    });
  }
}
const gapOf = (a, b) => Math.max(a.left - b.right, b.left - a.right, a.top - b.bottom, b.top - a.bottom);

test("every target is at least 44 pixels each way", SIZES, async () => {
  const large = (where) => {
    for (const { name, box } of targets()) holds(box.width >= 43.9 && box.height >= 43.9, `${where}: ${name} is ${box.width.toFixed(1)}×${box.height.toFixed(1)}`);
  };
  for (const at of ["#en", "#en-words", "#ar-words"]) {
    await opened({ at });
    large(at);
    for (const id of ["windows", "linux"]) {
      takeCard(id);
      large(`${at} with the card of ${id}`);
    }
    clickOn("[data-key=plain]");
    allReady();
    large(`the plain text of ${at}`);
  }
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { places } = Book.reader.scene;
    places.forEach((_, n) => {
      Book.reader.scene.show({ kind: "open", at: n });
      Book.reader.scene.areas.wayBack(12);
      large(`${lang}, place ${n}`);
    });
  }
});

// The box of a cap itself, which in a small window is less than what one clicks around it.
function capBox(one) {
  const [box, picture] = [one, one.querySelector("canvas")].map((part) => part.getBoundingClientRect());
  const { u } = Book.reader.scene.room;
  const across = (box.width - picture.width) / 2 + CAP.room * u;
  const down = (box.height - picture.height + capRise() * u) / 2 + CAP.room * u;
  return { left: box.left + across, right: box.right - across, top: box.top + down, bottom: box.bottom - down };
}

// Fails unless each two of `all` are at least `least` pixels apart.
function standApart(all, least) {
  all.forEach((a, n) => {
    for (const b of all.slice(n + 1)) holds(gapOf(a.box, b.box) >= least, `${a.name} and ${b.name} are ${gapOf(a.box, b.box).toFixed(1)} apart`);
  });
}

test("targets on the desk stand apart, and those on the page never hide each other", SIZES, async () => {
  // The last three have several names in one paragraph.
  for (const at of ["#en", "#en-contents", "#fr-words", "#ar-contents", "#en-mouse-grab-2", "#fr-mouse-text-2", "#ar-mouse-off"]) {
    await opened({ at });
    const all = targets();
    const caps = all.filter(({ one }) => one.dataset.key ?? one.dataset.cap);
    standApart(caps, 1.5);
    standApart(caps.map(({ one, name }) => ({ name, box: capBox(one) })), innerWidth >= 1366 ? 7.5 : 5.9);
    standApart(all.filter(({ one }) => one.closest(".contents")), 2.9);
    for (const { one, name, box } of all) {
      const found = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2)?.closest("a, button");
      const turns = ["next", "back"].includes(one.dataset.do);
      holds(found === one || turns, `${at}: ${found?.outerHTML.slice(0, 80)} lies over ${name}`);
    }
    for (const turn of all.filter(({ one }) => ["next", "back"].includes(one.dataset.do))) {
      const { left, right, bottom } = turn.box;
      const free = [left + 24, right - 24].map((x) => document.elementFromPoint(x, bottom - 24)?.closest("a, button"));
      holds(free.includes(turn.one), `${at}: the corner that turns ${turn.name} is covered`);
    }
    clickOn("[data-key=plain]");
    allReady();
    // The rows of the outline follow each other without a gap, as each is as high as a finger needs, and the cards pass
    // under the bar.
    const parts = Object.groupBy(targets(), ({ one }) => (one.closest(".contents") ? "rows" : one.closest("[data-page]") ? "cards" : "bar"));
    standApart(parts.rows ?? [], -0.1);
    standApart(parts.cards, 2.9);
    standApart(parts.bar, 2.9);
  }
});

// The box of the letter of `node` at `at`.
function letterBox(node, at) {
  const range = document.createRange();
  range.setStart(node, at);
  range.setEnd(node, at + 1);
  return range.getBoundingClientRect();
}

test("the marks around a name in a text never part from it at a line's end", SIZES, async () => {
  await opened({ at: "#ar-title" });
  const { pages, places } = Book.reader.scene;
  let count = 0;
  places.forEach((_, n) => {
    pages.show([[n, "start"], [n, "end"]]);
    for (const name of document.querySelectorAll(".now .page:not([hidden]) :is(p, li, dd) > :is(a.way, b)")) {
      const [before, after] = [name.previousSibling, name.nextSibling];
      if (name.getClientRects().length === 0 || !before?.textContent.endsWith("«") || !after?.textContent.startsWith("»")) continue;
      const own = name.getClientRects();
      const pairs = [[letterBox(before, before.length - 1), own[0]], [own[own.length - 1], letterBox(after, 0)]];
      count += 1;
      holds(pairs.every(([a, b]) => Math.max(a.top, b.top) < Math.min(a.bottom, b.bottom)), `place ${n}: “${name.textContent}” in “${name.parentElement.textContent}”`);
    }
  });
  holds(count > 5, `only ${count} names`);
});

test("a French mark never parts from its word: the space beside it does not break", ["wide"], () => {
  const walk = document.createTreeWalker(document.querySelector("#fr"), NodeFilter.SHOW_TEXT);
  const loose = [];
  for (let node = walk.nextNode(); node; node = walk.nextNode()) if (/ [»:;?!]|« /.test(node.data)) loose.push(node.data.trim());
  same(loose, []);
});

test("no line of the title page and the imprint lies on another", EVERY, async () => {
  // The room a script keeps above and below its letters may touch the next line's.
  const over = (a, b) => Math.min(a.right, b.right) > Math.max(a.left, b.left) && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > (a.bottom - a.top) / 3;
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const words = [...document.querySelectorAll(".now :is(.imprint, .title) :is(h1, p)")].map((one) => [one.textContent, linesIn(one, 1)]);
    const on = words.flatMap(([a, some], n) => words.slice(n + 1).filter(([, more]) => some.some((x) => more.some((y) => over(x, y)))).map(([b]) => `${a} on ${b}`));
    same([words.length, on], [6, []], lang);
  }
});

// The four corners of `box`, a little inside it.
const cornersOf = ({ left, right, top, bottom }) => [left + 2, right - 2].flatMap((x) => [top + 2, bottom - 2].map((y) => [x, y]));

// Fails unless a click on the name `way` goes to it, and one close around it too. Only its own letters are sure: where the
// areas around two names overlap, the later one in the text takes the click, and at the page's edge a control of the desk
// keeps its own place.
function takesItsClicks(way, where) {
  const wayAt = ([x, y]) => document.elementFromPoint(x, y)?.closest("a, button");
  const named = (one) => one?.outerHTML.slice(0, 80);
  for (const at of cornersOf(way.getBoundingClientRect())) {
    holds(wayAt(at) === way, `${where}: a click on “${way.textContent}” goes to ${named(wayAt(at))}`);
  }
  const middle = (one) => (one.getBoundingClientRect().top + one.getBoundingClientRect().bottom) / 2;
  for (const at of cornersOf(clickBox(way))) {
    const found = wayAt(at);
    const other = found && (!found.matches(".way") || Math.abs(middle(found) - at[1]) <= Math.abs(middle(way) - at[1]));
    holds(found === way || other, `${where}: a click beside “${way.textContent}” at ${at.map(Math.round)} goes to ${named(found)}`);
  }
}

test("a name in a text takes the clicks around it, and no line of text moves for it", EVERY, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { scene } = Book.reader;
    let count = 0;
    scene.places.forEach((_, n) => {
      scene.show({ kind: "open", at: n });
      for (const way of document.querySelectorAll(".now .page:not([hidden]) a.way")) {
        if (way.getClientRects().length === 0) continue;
        count += 1;
        takesItsClicks(way, `${lang}, place ${n}`);
        const line = parseFloat(getComputedStyle(way.parentElement).lineHeight);
        holds(way.getBoundingClientRect().height <= line + 0.5, `“${way.textContent}” is ${way.getBoundingClientRect().height} high in a line of ${line}`);
      }
    });
    holds(count > 20, `${lang}: only ${count} names to follow`);
  }
});
