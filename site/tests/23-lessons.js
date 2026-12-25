// The lessons' pages: their numbers on the pictures and in the steps, the names that lead to a lesson, and the way back.

const inBox = (inner, outer, by, above = by) => inner.left >= outer.left - by && inner.right <= outer.right + by && inner.top >= outer.top - above && inner.bottom <= outer.bottom + by;

// Fails when the number `spot` lies on a line of words of its page. The box of a line has a little air under its letters.
function clearOfWords(spot, where) {
  const { u } = Book.reader.scene.room;
  const [box] = inUnits([spot.getBoundingClientRect()], u);
  const under = linesIn(spot.closest(".page"), u).find((line) => gapOf(line, box) < -0.5);
  holds(!under, `${where}: “${spot.textContent}” lies on “${under?.words}”`);
}

test("each step's number stands once on a picture beside it, and each number on a picture has its step", EVERY, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    allReady();
    const { pages, places, room } = Book.reader.scene;
    // A lesson may take several pages, and its steps go on over them.
    for (const { dataset: { page: name } } of document.querySelectorAll(".now .lesson:not([data-with])")) {
      const lesson = (what) => [...document.querySelectorAll(`.now :is([data-page="${name}"], [data-with="${name}"]) ${what}`)].map((one) => one.textContent);
      const [steps, marks] = [lesson("li > .step"), lesson(".spot")];
      same(steps, steps.map((_, n) => String(n + 1)), `${lang}, ${name}: the steps`);
      holds(steps.length >= 3 && steps.length <= 5, `${lang}: ${name} has ${steps.length} steps`);
      // What a step tells in words alone has no place on a picture: a whole lesson without pictures, or one step.
      const told = lesson("li[data-told] > .step");
      const pictured = lesson(".shot").length > 0 ? steps.filter((step) => !told.includes(step)) : [];
      same([...marks].sort(), pictured, `${lang}, ${name}: the numbers on the pictures`);
    }
    places.forEach((_, n) => {
      pages.show([[n, "start"], [n, "end"]]);
      for (const one of document.querySelectorAll(".now .page:not([hidden]) .shot :is(.spot, .tag > .way, .line)")) {
        const box = one.getBoundingClientRect();
        if (box.width === 0) continue;
        const picture = one.closest(".shot").getBoundingClientRect();
        // A name stands over its picture, and a number may stand above a line that runs close to the picture's edge.
        const [over, above] = one.matches(".way") ? [36, 36] : one.matches(".spot") ? [13, 18] : [13, 13];
        const where = `${lang}, place ${n}`;
        holds(inBox(box, picture, over * room.u, above * room.u), `${where}: “${one.className} ${one.textContent}” is not on its picture`);
        if (one.matches(".spot")) clearOfWords(one, where);
      }
    });
  }
});

test("two numbers on a page never touch", SIZES, async () => {
  let pairs = 0;
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { pages, places, room } = Book.reader.scene;
    places.forEach((_, n) => {
      pages.show([[n, "start"], [n, "end"]]);
      for (const page of document.querySelectorAll(".now .page:not([hidden])")) {
        const all = [...page.querySelectorAll(".spot")].map((one) => ({ step: one.textContent, box: one.getBoundingClientRect() })).filter(({ box }) => box.width > 0);
        for (const [i, a] of all.entries()) {
          for (const b of all.slice(i + 1)) {
            pairs += 1;
            const by = gapOf(a.box, b.box) / room.u;
            holds(by >= 1, `${lang}, ${page.dataset.page}: the numbers ${a.step} and ${b.step} are ${by.toFixed(1)} apart`);
          }
        }
      }
    });
  }
  holds(pairs > 60, `${pairs} pairs were looked at`);
});

test("every picture is there by day and in the evening, sharp, and says what it shows", EVERY, async () => {
  for (const evening of [false, true]) {
    for (const lang of Book.langs) {
      await opened({ at: `#${lang}-title`, evening });
      const { pages, places } = Book.reader.scene;
      const found = new Set();
      for (const n of places.keys()) {
        pages.show([[n, "start"], [n, "end"]]);
        for (const shot of document.querySelectorAll(".now .page:not([hidden]) .shot")) {
          const [seen, ...more] = [...shot.querySelectorAll("img, svg")].filter((one) => one.getClientRects().length > 0);
          if (!seen) continue;
          found.add(shot);
          await seen.decode();
          same([more.length, seen.className, seen.alt.length > 20], [0, evening ? "evening" : "day", true], `${lang}: ${seen.alt}`);
          const { width } = seen.getBoundingClientRect();
          holds(seen.naturalWidth >= width, `${lang}: “${seen.alt}” of ${seen.naturalWidth} points stands ${width.toFixed(0)} pixels wide`);
        }
      }
      same(found.size, document.querySelectorAll(`#${lang} .shot`).length, `${lang}: the pictures one sees`);
    }
  }
});

// A pen that has drawn the picture `image` in its full size, on the paper of the page or on nothing.
function penOf(image, paper = "transparent") {
  const { naturalWidth: wide, naturalHeight: high } = image;
  const pen = canvasOf(wide, high).getContext("2d", { willReadFrequently: true });
  pen.fillStyle = paper;
  pen.fillRect(0, 0, wide, high);
  pen.drawImage(image, 0, 0);
  return pen;
}

// The points of the picture `image` on `paper` that lie under `box`, in pixels of the window: how light each is, row by row.
function pointsUnder(image, box, paper = litPaper(Book.look, Book.reader.scene.evening)) {
  const { left, top, width, height } = image.getBoundingClientRect();
  const { naturalWidth: wide, naturalHeight: high } = image;
  const pen = penOf(image, paper);
  const [by, down] = [wide / width, high / height];
  const [x, y] = [(box.left - left) * by, (box.top - top) * down].map((v) => Math.max(0, Math.round(v)));
  const [w, h] = [Math.min(wide, (box.right - left) * by) - x, Math.min(high, (box.bottom - top) * down) - y].map(Math.round);
  if (w <= 0 || h <= 0) return [];
  const { data } = pen.getImageData(x, y, w, h);
  return Array.from({ length: h }, (_, row) => Array.from({ length: w }, (_, n) => shine(data.subarray((row * w + n) * 4, (row * w + n) * 4 + 3))));
}

// Runs `look(one, image, where)` for each thing on a picture that `what` finds, on every page, in both looks and all languages.
async function overPictures(what, look) {
  for (const evening of [false, true]) {
    for (const lang of Book.langs) {
      await opened({ at: `#${lang}-title`, evening });
      const { pages, places } = Book.reader.scene;
      for (const n of places.keys()) {
        pages.show([[n, "start"], [n, "end"]]);
        for (const one of document.querySelectorAll(`.now .page:not([hidden]) ${what}`)) {
          const image = [...one.closest(".shot").querySelectorAll("img")].find((each) => each.getClientRects().length > 0);
          if (!image) continue;
          await image.decode();
          look(one, image, { evening, name: `${lang}, ${evening ? "evening" : "day"}: “${image.alt.slice(0, 40)}”` });
        }
      }
    }
  }
}

// Whether most of the picture `image` is light, as the installer's pages are in the evening too.
function isLight(image) {
  const all = pointsUnder(image, image.getBoundingClientRect()).flat();
  return all.filter((light) => light > 0.4).length > all.length / 2;
}

test("a number on a picture hides no word, no arrow and no light of a key", ["wide", "phone", "low"], async () => {
  const hidden = [];
  await overPictures(".spot", (spot, image, { evening, name }) => {
    const count = (hides, paper) => pointsUnder(image, spot.getBoundingClientRect(), paper).flat().filter(hides).length;
    const dark = (light) => light < 0.05;
    // By day what one reads by is darker than all else, in the evening lighter.
    let under = count(evening ? (light) => light > 0.4 : dark);
    // On a light picture it is dark then too, and the dark paper around it is nothing to read.
    if (evening && under > 2 && isLight(image)) under = count(dark, "white");
    // A point or two are where a ring's line meets a file's.
    if (under > 2) hidden.push(`${name}, ${spot.textContent}: ${under}`);
  });
  same(hidden, [], "what the numbers hide");
});

test("no picture of the running app brings a paper of its own", ["wide"], async () => {
  const [brought, seen] = [new Set(), new Set()];
  await overPictures(".shot > img:first-child", (_, image, { evening, name }) => {
    // Those that only stand in for one have all colours, and those of the app a list of them.
    if (seen.has(image) || !indexed(image)) return;
    seen.add(image);
    const paper = litPaper(Book.look, evening).match(/\w\w/g).map((part) => parseInt(part, 16));
    const { naturalWidth: wide, naturalHeight: high } = image;
    const { data } = penOf(image).getImageData(0, 0, wide, high);
    let count = 0;
    for (let i = 0; i < data.length; i += 4) if (data[i + 3] === 255 && paper.every((v, c) => v === data[i + c])) count += 1;
    if (count > 0) brought.add(`${name}: ${count}`);
  });
  holds(seen.size > 60, `${seen.size} pictures were looked at`);
  same([...brought], [], "the pictures with a paper of their own");
});

// Whether a PNG's points name colours of a list, which its head says.
const indexed = (image) => atob(image.src.split(",")[1].slice(0, 40)).charCodeAt(25) === 3;

// How much the points of a row under a line may differ, by day and in the evening. The edge of a key makes up to 0.24 and
// 0.12, a small sign at a key's corner 0.40 and more by day and 0.14 to 0.33 in the evening.
const SIGN_FROM = { day: 0.3, evening: 0.15 };

test("the line from a name to its key crosses none of the keyboard's small signs", ["wide", "phone"], async () => {
  const crossed = [];
  let seen = 0;
  await overPictures(".line", (line, image, { evening, name }) => {
    const { left, right, top, bottom } = line.getBoundingClientRect();
    const near = Book.reader.scene.room.u;
    // It ends at the key, whose own corner is round.
    const rows = pointsUnder(image, { left: left - near, right: right + near, top, bottom: bottom - near });
    const limit = SIGN_FROM[evening ? "evening" : "day"];
    const count = rows.filter((row) => Math.max(...row) - Math.min(...row) > limit).length;
    seen += 1;
    if (count > 0) crossed.push(`${name}, at ${Math.round(left)}: ${count} of ${rows.length} rows`);
  });
  holds(seen >= 12, `${seen} lines were looked at`);
  same(crossed, [], "what the lines cross");
});

test("every picture can be drawn once it is asked for", ["wide"], async () => {
  await Book.ready;
  await shotsReady();
  const all = [...document.querySelectorAll(".shot > :is(img, svg)")];
  holds(all.length > 0, "the page has no pictures");
  for (const one of all) holds(one.complete && one.naturalWidth > 0, `“${one.alt ?? one.outerHTML}” is not there`);
});

test("a picture without words is there once for all languages", ["wide"], async () => {
  for (const lang of Book.langs) await opened({ at: `#${lang}-mouse-menu` });
  const shown = Book.langs.map((lang) => document.querySelector(`#${lang}-mouse-menu .large .day`).src);
  same([shown.length, new Set(shown).size], [3, 1], "the ring's pictures");
});

// The pictures that lie open with the steps that belong to each, all as boxes in units.
function partsHere() {
  const { u } = Book.reader.scene.room;
  const seen = [...document.querySelectorAll(".now .page:not([hidden]) .part")].filter((part) => part.getClientRects().length > 0);
  return seen.map((part) => ({
    part, column: columnWide(), ...Object.fromEntries([["figure", "figure"], ["words", ":scope > :is(ol, p)"]].map(([name, what]) => [name, inUnits([part.querySelector(what).getBoundingClientRect()], u)[0]])),
  }));
}

test("a step stands right beside its picture or under it, and the ring is seen first", SIZES, async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { pages, places, room } = Book.reader.scene;
    let [count, rings] = [0, 0];
    places.forEach((_, n) => {
      pages.show([[n, "start"], [n, "end"]]);
      for (const { part, column, figure, words } of partsHere()) {
        count += 1;
        const where = `${lang}, place ${n}: “${part.textContent.trim().slice(0, 40)}”`;
        holds(gapOf(figure, words) > 0 && Math.hypot(Math.max(0, gapAcross(figure, words)), Math.max(0, words.top - figure.bottom)) < 30, `${where} stands away from its picture`);
        const share = (figure.right - figure.left) / column;
        holds(share >= (part.matches(".large") ? 0.9 : 0.47), `${where}: its picture takes ${share.toFixed(2)} of the column`);
        const ring = part.querySelector(".large [data-put=ring]");
        if (ring) {
          const wide = share * markBox(ring, false)[2] / 100;
          rings += 1;
          holds(wide >= 0.46, `${where}: the ring takes ${wide.toFixed(2)} of the column`);
        }
      }
    });
    same([count, rings], [document.querySelectorAll(`#${lang} .part`).length, 1], `${lang}: the pictures and rings in a window ${room.shape}`);
  }
});
const gapAcross = (a, b) => Math.max(a.left - b.right, b.left - a.right);

test("a name in a text leads to its lesson, and one click leads back", EVERY, async () => {
  // A name of the app, a name in an answer, words of ours that lead to a page, and all of it from the right.
  for (const [lang, page, to] of [["en", "works", "several"], ["en", "asks", "menu"], ["en", "menu-2", "before"], ["ar", "works", "several"]]) {
    const { rest, address, view } = await opened({ at: `#${lang}-mouse-${page}` });
    const seen = (what = "a.way") => [...document.querySelectorAll(`.now [data-page=mouse-${page}] ${what}`)].find((one) => one.getClientRects().length > 0);
    // In a small window it may stand on a later part of the page.
    while (!seen()) {
      pressKey("PageDown");
      rest();
    }
    const from = view().at;
    const back = document.querySelector(".now [data-do=return]");
    same(back.hidden, true, "a way back before one went anywhere");
    const number = seen(".folio").textContent;
    clickOn(seen());
    same([view().kind, back.hidden], ["turning", true]);
    rest();
    same([lying().includes(`mouse-${to}`), address.now, back.hidden], [true, `#${lang}-mouse-${to}`, false], lang);
    same(back.textContent.trim().split(" ").pop(), number, "the number it names");
    // It stays while the reader leafs on.
    pressKey("PageUp");
    rest();
    same(back.hidden, false);
    clickOn("[data-do=return]");
    rest();
    same([view().at, address.now, back.hidden], [from, `#${lang}-mouse-${page}`, true]);
  }
});

test("a name whose lesson lies open already moves nothing, and is no place to come back to", ["wide"], async () => {
  const { rest, address, view } = await opened({ at: "#en-words-password" });
  const from = view().at;
  const back = document.querySelector(".now [data-do=return]");
  clickOn("[data-page=words-password] a.way[href$=words-pause]");
  rest();
  same([view().at, address.now, document.activeElement.dataset.page, back.hidden], [from, "#en-words-pause", "words-pause", true]);
  pressKey("PageDown");
  rest();
  same([view().at, back.hidden, Book.reader.trail], [from + 1, true, []], "a page on");
  // A place kept before stays.
  Book.reader.go("words-works");
  rest();
  Book.reader.follow("words-password");
  rest();
  Book.reader.follow("words-pause");
  rest();
  same([back.hidden, Book.reader.trail.length], [false, 1], "after a name before it");
  back.click();
  rest();
  same(lying()[0], "words-works");
});

test("the way back leads to the same part of a page, over several names, and ends with another way", ["low"], async () => {
  const { rest, view } = await opened({ at: "#en-mouse-menu" });
  const back = document.querySelector(".now [data-do=return]");
  pressKey("PageDown");
  rest();
  const from = view().at;
  same([nameAt(Book.reader.scene.places, from), partAt(Book.reader.scene.places, from)], ["mouse-menu", 1]);
  Book.reader.follow("mouse-works");
  rest();
  Book.reader.follow("mouse-how");
  rest();
  same(Book.reader.trail.length, 2);
  back.click();
  rest();
  same([lying(), back.hidden], [["mouse-works"], false]);
  back.click();
  rest();
  same([view().at, back.hidden], [from, true]);
  Book.reader.follow("mouse-menu");
  rest();
  clickOn("[data-key=lamp]");
  same(back.hidden, false, "after the lamp");
  Book.reader.go("contents");
  rest();
  same([back.hidden, Book.reader.trail], [true, []], "after another way");
  Book.reader.follow("mouse-menu");
  rest();
  pressKey("Escape");
  rest();
  same([back.hidden, Book.reader.trail], [true, []], "in the closed book");
});

test("a lesson that works only once Linux has its password says so and leads there", ["wide"], () => {
  // What a click with one of these keys does needs the system's leave; Settings does not.
  const needs = ["mouse-menu", "mouse-grab", "mouse-text", "mouse-several"];
  for (const lang of Book.langs) {
    for (const name of needs) {
      const ways = document.querySelectorAll(`#${lang} :is([data-page=${name}], [data-with=${name}]) a.way[href="#${lang}-mouse-before"]`);
      same(ways.length, 1, `${lang}: the ways from ${name} to what comes before it`);
    }
  }
});

test("a chapter's list leads to each of its lessons once, in their order, then to what works and to the questions", ["wide"], () => {
  for (const lang of Book.langs) {
    // A page that explains stands in the list too, but for the one right behind a chapter's opening.
    const pages = [...document.querySelectorAll(`#${lang} :is(.lesson:not([data-with]), .how:not(.opening + .how), .works, .asks)`)].map((one) => one.id);
    const ways = [...document.querySelectorAll(`#${lang} .ways a`)].map((one) => one.getAttribute("href").slice(1));
    holds(pages.length > 0, "no lesson");
    same(ways, pages, lang);
  }
});

test("every name in a text that is no lesson's own leads somewhere else", ["wide"], () => {
  const ways = [...document.querySelectorAll("[data-page] a.way")];
  holds(ways.length > 0, "no name leads anywhere");
  for (const way of ways) {
    const { name } = readAddress(way.getAttribute("href"), Book.langs);
    const page = way.closest("[data-page]");
    holds(page.dataset.page !== name && page.dataset.with !== name, `${page.id} leads to itself`);
  }
});
