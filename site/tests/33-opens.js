// Opening the book must not take longer with more pages, so nothing is done to one before it comes near. These tests count
// what is done; `site speed` takes the times.

// What is done to the pages from now on: `pages` names those of `lang` that are written on, shown or laid out unseen, and
// `end` looks no longer. To hide a page is no work, as the browser then leaves it out.
function watched() {
  const seen = [];
  const eye = new MutationObserver((list) => seen.push(...list));
  eye.observe(document.body, { subtree: true, childList: true, attributes: true, attributeOldValue: true });
  const hides = ({ attributeName, oldValue }) => attributeName === "hidden" && oldValue === null;
  return {
    pages(lang) {
      seen.push(...eye.takeRecords());
      const done = seen.filter((one) => !hides(one)).map(({ target }) => target.closest(`#${lang} [data-page]`));
      return [...new Set(done)].filter((page) => page).map((page) => page.dataset.page);
    },
    end: () => eye.disconnect(),
  };
}

const OPENS = ownRooms("opens", ["wide", "phone"]);
const drawings = (lang) => document.querySelectorAll(`#${lang} .shot > svg`).length;

test("the closed book opens with nothing done to any of its pages", OPENS, async () => {
  for (const lang of await unread()) {
    const count = drawings(lang);
    history.replaceState(null, "", `#${lang}`);
    const eye = watched();
    Book.open(given());
    await Book.ready;
    same([Book.reader.machine.closed, Book.reader.wishes.lang], [true, lang], "the book");
    same([eye.pages(lang), count > 0, drawings(lang)], [[], true, count], `${lang}: the pages, and the pictures not made`);
    eye.end();
    Book.leave();
  }
  history.replaceState(null, "", location.pathname);
});

test("before that the browser lays out no page, and shows them all where the book does not come", OPENS, async () => {
  await unread();
  const { body } = document;
  const { className } = body;
  body.className = "";
  const pages = [...document.querySelectorAll("[data-page]")];
  // Nothing has hidden them yet.
  for (const page of pages) page.hidden = false;
  const seen = () => pages.filter((page) => page.getClientRects().length > 0).length;
  same([seen(), getComputedStyle(body).visibility], [0, "hidden"], "while the book is awaited");
  for (const wait of document.getAnimations()) wait.finish();
  same([seen(), getComputedStyle(body).visibility], [pages.length, "visible"], "when it did not come");
  body.className = className;
});

test("another language makes ready no more than what lies open there", OPENS, async () => {
  const [first, ...more] = await unread();
  const { clock } = await opened({ at: `#${first}-mouse-how`, live: true, asCame: true });
  await clock.calm();
  for (const lang of [...more, first]) {
    const { lang: last } = Book.reader.wishes;
    const eye = watched();
    Book.speak(lang);
    same(eye.pages(lang).sort(), lying().sort(), `to ${lang}: the pages`);
    // Those of the last language that were near are put back as they came.
    const left = eye.pages(last);
    holds(left.length <= AROUND, `to ${lang}: something was done to ${left.length} pages of the last language`);
    eye.end();
    await clock.calm();
  }
});
// The most pages that lie at a place and at those beside it.
const AROUND = 6;

test("while nothing happens all pictures of the language at hand are made", OPENS, async () => {
  const [lang] = await unread();
  holds(drawings(lang) > 0, "no picture is left to make");
  const { clock } = await opened({ at: `#${lang}-start`, live: true, asCame: true });
  await clock.calm();
  same(drawings(lang), 0, "the count of pictures not made");
});

test("a far jump shows the pictures of pages never seen while the leaves turn", OPENS, async () => {
  const [lang] = await unread();
  const [far] = [...document.querySelectorAll(`#${lang} [data-page]`)].filter((page) => page.querySelector(".shot")).map((page) => page.dataset.page).slice(-1);
  const { clock, view } = await opened({ at: `#${lang}-start`, live: true, asCame: true });
  // As soon as a hand can be: only the first errands are done.
  clock.tick(HandClock.FRAME);
  await null;
  Book.reader.go(far);
  const drawn = new Set();
  while (view().kind !== "open") {
    await null;
    clock.tick(HandClock.FRAME);
    if (view().kind === "turning") for (const name of STOCK.keys()) drawn.add(name);
  }
  const { pages, places } = Book.reader.scene;
  const { at } = Book.reader.machine;
  const side = places[at].start.names.includes(far) ? "start" : "end";
  same(lying().includes(far), true, "the jump's end");
  holds([...drawn].some((name) => name.startsWith(`page ${at} `)), "the last leaf was not drawn");
  same([...drawn].filter((name) => name.includes(" bare ")), [], "what was drawn without its pictures");
  same([pages.there(at, side), drawings(lang) > 0 || Book.reader.scene.room.single], [true, true], "the pictures there, and elsewhere");
});

test("paper gets the pictures of pages never seen", OPENS, async () => {
  const [lang] = await unread();
  await opened({ at: `#${lang}`, asCame: true });
  holds(drawings(lang) > 0, "no picture is left to make");
  dispatchEvent(new Event("beforeprint"));
  await null;
  const all = [...document.querySelectorAll(`#${lang} .shot > :is(svg, img)`)];
  same(all.filter((image) => !image.complete).length, 0, "the count of pictures that are not there");
});

// Fails unless the plain text has the picture of every lesson in each language.
async function allPictured(where) {
  await null;
  const all = [...document.querySelectorAll(".now .shot > :is(svg, img)")];
  same([all.length > 0, all.filter((image) => !image.complete).length], [true, 0], `${where}: the pictures, and how many are not there`);
}

// A phone's book has made all pictures before one can go from it to the reading page, as it cuts each page for its window.
const WAITS = ownRooms("opens", ["wide"]);

test("on the reading page a card is ready before one sees it, and the others wait", WAITS, async () => {
  const [lang] = await unread();
  await opened({ at: `#${lang}-start-parts`, asCame: true });
  clickOn("[data-key=plain]");
  await painted();
  const lessons = [...document.querySelectorAll(".now .flow")].filter((page) => page.querySelector(".shot"));
  const bare = () => lessons.filter((page) => page.querySelector(".shot > svg"));
  holds(!lessons.at(-1).firstElementChild.checkVisibility({ contentVisibilityAuto: true }), "the last lesson is laid out");
  const inView = () => lessons.filter((page) => {
    const { top, bottom } = page.getBoundingClientRect();
    return top < innerHeight && bottom > 0;
  });
  for (const page of [null, lessons.at(-1), lessons[Math.floor(lessons.length / 2)]]) {
    page?.scrollIntoView();
    await painted();
    await painted();
    same([inView().length > 0, inView().filter((one) => bare().includes(one)).length], [true, 0], "the lessons in the window, and those without their pictures");
  }
  holds(bare().length > lessons.length / 2, `only ${bare().length} of ${lessons.length} lessons wait`);
});

test("paper gets the pictures and numbers of cards that never came near", WAITS, async () => {
  const [lang] = await unread();
  await opened({ at: `#${lang}-start`, asCame: true });
  clickOn("[data-key=plain]");
  holds(drawings(lang) > 0, "no picture is left to make");
  dispatchEvent(new Event("beforeprint"));
  await allPictured("on paper");
  same([...document.querySelectorAll(".now .steps ol > li")].filter((line) => !line.querySelector(".step")).length, 0, "the count of steps without their number");
});

test("the plain text shows all pictures with their numbers in every language", OPENS, async () => {
  const [lang] = await unread();
  await opened({ at: `#${lang}-start`, asCame: true });
  clickOn("[data-key=plain]");
  for (const one of Book.langs) {
    Book.follow(`#${one}`);
    Book.reading.dress(document.querySelectorAll(".now [data-page]"));
    await allPictured(`the plain text in ${one}`);
    const spots = [...document.querySelectorAll(".now .spot:not([data-at=''])")];
    same(spots.filter((spot) => spot.textContent !== spot.dataset.step || spot.style.left === "").length, 0, `${one}: the count of numbers that are not on their pictures`);
  }
});

test("a fault at the start leaves the plain text its pictures", OPENS, async () => {
  await unread();
  const { look } = Book;
  Book.look = undefined;
  Book.open(Promise.reject(new Error(FAULT)));
  await Book.ready.catch(() => {});
  Book.fault = null;
  Book.reading.dress(document.querySelectorAll(".now [data-page]"));
  await allPictured("after the fault");
  Book.open(Promise.resolve(look));
  await Book.ready;
});

// The languages whose pages are cut for this window.
const cutThere = () => Book.langs.filter((lang) => [...STOCK.keys()].some((name) => name.startsWith(`parts ${lang} `)));

test("a click while the book gets warm leaves the other languages' pages cut", OPENS, async () => {
  await unread();
  const { clock } = await opened({ at: "#en-mouse-how", live: true, asCame: true });
  for (const resting of clock.pictures()) {
    if (resting || Book.reader.scene.warm) break;
    await null;
  }
  pressKey("PageDown");
  await clock.calm();
  same(cutThere(), Book.langs, "the languages that are cut");
});

test("a closed book stays at its place, however fast its lamp turns", OPENS, async () => {
  const [lang] = await unread();
  const { clock } = await opened({ at: `#${lang}-mouse-how`, live: true, asCame: true });
  if (Book.reader.scene.room.single) pressKey("PageDown");
  await clock.calm();
  pressKey("Escape");
  await clock.calm();
  const { at } = Book.reader.machine;
  for (let n = 0; n < 2; n += 1) Book.lamp();
  same([Book.reader.machine.closed, Book.reader.machine.at], [true, at], "the closed book, and its place");
});

test("a closed book has its true cover before the pictures of far pages", ["wide-opens"], async () => {
  const [lang] = await unread();
  const { clock } = await opened({ at: `#${lang}`, live: true, asCame: true });
  const { pages, shelf } = Book.reader.scene;
  let covered = null;
  pages.shots = function* () {
    covered ??= [...STOCK.keys()].some((name) => name.startsWith(`board 0 ${shelf.fine} `));
    yield* Pages.prototype.shots.call(this);
  };
  await clock.calm();
  same([covered, drawings(lang)], [true, 0], "the cover when the pictures begin, and the pictures not made at rest");
});
