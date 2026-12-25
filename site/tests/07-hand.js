// A reader for the tests: a book on a clock that stands still, and a hand that clicks and presses keys.

// Runs what waits for a frame, and nothing that waits for a rest: what is seen while no errand is done yet.
class HandClock extends TestClock {
  after() {}

  frame(run) {
    this.waiting.push({ at: this.time + HandClock.FRAME, run });
  }
}
HandClock.FRAME = 100;

// Runs the errands too, some between two frames as in a browser. Work takes time: each look at it is a little later.
class LiveClock extends HandClock {
  now() {
    this.time += LiveClock.LOOK;
    return this.time;
  }

  after(ms, run) {
    this.waiting.push({ at: this.time + ms, run });
  }

  // Goes on until nothing moves and no errand is left.
  quiet() {
    for (const resting of this.pictures()) if (resting) return;
    throw new Error("the book does not come to rest");
  }

  // The same with a moment between any two pictures, in which the browser reads what was asked for.
  async calm() {
    for (const resting of this.pictures()) {
      if (resting) return;
      await null;
    }
    throw new Error("the book does not come to rest");
  }

  // Goes on picture by picture, and says after each whether the book rests.
  *pictures() {
    for (let n = 0; n < LiveClock.LONG; n += 1) {
      this.tick(HandClock.FRAME);
      const { turns, errands } = Book.reader;
      yield !turns && errands.list.length === 0;
    }
  }
}
LiveClock.LOOK = 1;
LiveClock.LONG = 2000;

// A place to keep things that stays in the test.
const drawer = (first = null) => {
  const all = first === null ? {} : { [RIBBON]: first };
  return { all, getItem: (name) => all[name] ?? null, setItem: (name, value) => (all[name] = value) };
};

// Makes all pictures of the page, and waits until they can be drawn.
async function shotsReady() {
  shotsIn(document);
  const missing = [...document.querySelectorAll(".shot > img")].filter((image) => !image.complete);
  await Promise.all(missing.map((image) => new Promise((done) => Object.assign(image, { onload: done, onerror: done }))));
}

// Makes every page ready, with its numbers and its marks, as when the reader has gone through the whole book, or through
// the reading page if that is there.
function allReady() {
  if (Book.reading) {
    const pages = document.querySelectorAll(".now [data-page]");
    for (const { style } of pages) style.contentVisibility = "visible";
    return Book.reading.dress(pages);
  }
  const { pages, places } = Book.reader.scene;
  return pages.near([...places.keys()]);
}

// Lays out a book with these `wishes` at the address `at`, with what the ribbon `kept`; its errands run only when it is
// `live`, and with a `size` the window is as large while it is made. All pictures are read before, which no reader has on a
// first visit: a test of that says `asCame` and begins with `firstVisit`.
async function opened({ at = "", kept: last = null, store = drawer(last), live = false, asCame = false, size = [innerWidth, innerHeight], ...wishes } = {}) {
  await Book.ready;
  if (!asCame) await shotsReady();
  const clock = live ? new LiveClock() : new HandClock();
  const address = {
    now: at,
    steps: 0,
    get: () => address.now,
    set: (text, step) => Object.assign(address, { now: text, steps: address.steps + (step ? 1 : 0) }),
  };
  const lang = readAddress(at, Book.langs)?.lang ?? "en";
  const evening = matchMedia("(prefers-color-scheme: dark)").matches;
  inWindow(...size, () => Book.start({ lang, evening, ...wishes }, { clock, address, ribbon: new Ribbon(() => store) }));
  const rest = () => (live ? clock.quiet() : clock.tick(3000));
  return { clock, address, store, rest, view: () => Book.reader.machine.view(clock.time) };
}

// The points of the desk's picture.
function desktop() {
  const { canvas, pen } = Book.reader.scene.ground;
  return new Uint32Array(pen.getImageData(0, 0, canvas.width, canvas.height).data.buffer);
}

// How many of the desk's points differ from a new drawing of the place where the book lies.
function stale() {
  const { scene, machine } = Book.reader;
  const now = desktop();
  emptyStock();
  if (!machine.closed) whole(scene.shelf.bed(machine.at));
  scene.ground.shown = "";
  scene.show(machine.view(Infinity));
  return desktop().reduce((count, point, n) => count + (point === now[n] ? 0 : 1), 0);
}

// Clicks what lies at x, y units of the room, as the reader's hand would find it. No test's click may leave the page.
function clickAt(x, y) {
  const { u } = Book.reader.scene.room;
  const found = document.elementFromPoint(x * u, y * u)?.closest("a, button");
  holds(found, `nothing to click at ${x}, ${y}`);
  holds(!found.matches('a:not([href^="#"])'), `a click at ${x}, ${y} would leave the page`);
  found.click();
  return found;
}

const clickOn = (what) => {
  const box = (typeof what === "string" ? document.querySelector(`.now ${what}`) : what).getBoundingClientRect();
  const { u } = Book.reader.scene.room;
  return clickAt((box.left + box.width / 2) / u, (box.top + box.height / 2) / u);
};

// Lays the card of the big key `id` on the desk. The one that lies there goes first, as it may lie over the key.
function takeCard(id) {
  if (Book.reader.scene.cards.open) pressKey("Escape");
  return clickOn(`[data-key=${id}]`);
}

const pressKey = (key, target = document.body) => target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));

// The names of the pages one can see and hear.
const lying = () => [...document.querySelectorAll(".now [data-page]")].filter((page) => !page.hidden).map((page) => page.dataset.page);
