// Which page lies where: a chapter of several pages, and in a small window a page that takes several of the book's.

// The sides of all places in the order one reads them, each with its number.
const sidesRead = (places) => places.flatMap((place, n) => ["start", "end"].map((side) => ({ ...place[side], n, side, at: numberAt(places, n, side) })));

test("a chapter of several pages begins on a left page, and every page has the next number", ["wide"], () => {
  const places = placesOf(false);
  const sides = sidesRead(places);
  same(sides.slice(3).map(({ at }) => at), sides.slice(3).map((_, n) => n + 1), "the numbers");
  same([...new Set(sides.flatMap(({ names }) => names))], BOOK.pages, "the pages");
  for (const [first, ...more] of BOOK.chapters) {
    const from = sides.findIndex(({ names }) => names.includes(first));
    if (more.length > 0) same(sides[from].side, "start", `${first} begins at the`);
    same(sides.slice(from, from + more.length + 1).map(({ names }) => names[0]), [first, ...more], `the pages of ${first}`);
    same(numberOf(places, first), sides[from].at, `the number of ${first}`);
  }
});

test("in a small window a long page goes on over the next ones", ["wide"], () => {
  const [name] = BOOK.chapters.find((pages) => pages.length > 1);
  const places = placesOf(true, { [name]: 3 });
  const at = placeOf(places, name);
  same([0, 1, 2, 3].map((n) => places[at + n].end), [...[0, 1, 2].map((part) => ({ names: [name], part })), { names: [BOOK.pages[BOOK.pages.indexOf(name) + 1]], part: null }]);
  same([0, 1, 2, 9].map((part) => placeOf(places, name, part)), [at, at + 1, at + 2, at + 2]);
  same([numberAt(places, at, "end"), numberOf(places, name), partAt(places, at + 2)], [at, at, 2]);
});

test("nothing of a page is lost or shown twice where it is cut", ["phone", "low", "tiny"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    seenOnce(lang);
  }
});

test("the words that begin a column stand at its top, on every page and every part of one", ["wide", "phone", "low"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { pages, places } = Book.reader.scene;
    let count = 0;
    places.forEach((_, n) => {
      pages.show([[n, "start"], [n, "end"]]);
      for (const page of document.querySelectorAll(".now .flow:not([hidden])")) {
        const top = page.getBoundingClientRect().top + parseFloat(getComputedStyle(page).paddingTop);
        // What stands highest at each place across the page: a piece beside a picture is not the first of its column.
        const first = new Map();
        for (const one of page.querySelectorAll(PIECES)) {
          for (const box of one.getClientRects()) {
            const column = Math.round(box.left / (box.width || 1));
            if (box.width > 0 && !(first.get(column)?.box.top <= box.top)) first.set(column, { one, box });
          }
        }
        for (const { one, box } of first.values()) {
          if (!one.matches(".notes > p, .steps > ol > li")) continue;
          count += 1;
          holds(Math.abs(box.top - top) < 1, `${lang}, place ${n}: “${one.textContent.slice(0, 24)}” begins ${(box.top - top).toFixed(1)} under its column's top`);
        }
      }
    });
    holds(count > 0, `${lang}: no column begins with a note or a step`);
  }
});

test("where a page is cut, what goes over to the next is more than a few lines", ["phone", "tiny"], async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { scene } = Book.reader;
    scene.places.forEach(({ end: { names: [name], part } }, n) => {
      if (!part || partCount(name) > part + 1 || name === "contents") return;
      scene.show({ kind: "open", at: n });
      const boxes = [...document.querySelectorAll(`.now [data-page="${name}"] :is(${PIECES})`)].map((one) => one.getBoundingClientRect()).filter(({ width }) => width > 0);
      const high = (Math.max(...boxes.map((box) => box.bottom)) - Math.min(...boxes.map((box) => box.top))) / scene.room.u;
      holds(high > 150, `${lang}: ${name} ends with a page of ${high.toFixed(0)} units`);
    });
  }
});
const partCount = (name) => Book.reader.scene.places.filter(({ end }) => end.names.includes(name)).length;

test("another language keeps the reader at the same part of a page", ["low"], async () => {
  const { rest } = await opened({ at: "#en-mouse-menu" });
  pressKey("PageDown");
  rest();
  const part = () => partAt(Book.reader.scene.places, Book.reader.machine.at);
  same([part(), lying()], [1, ["mouse-menu"]]);
  for (const lang of ["fr", "ar", "en"]) {
    Book.speak(lang);
    same([part(), lying()], [1, ["mouse-menu"]], lang);
  }
});
