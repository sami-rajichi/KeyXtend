// How much memory the pictures take, whoever holds them: both stores, a piece of work that was left, or the page itself.

// Notes every list of numbers and every canvas made while it watches, and counts those nothing has let go of.
class Ledger {
  static LISTS = ["Float32Array", "Float64Array", "Int32Array", "Uint32Array", "Uint8Array", "Uint8ClampedArray", "ImageData"];

  constructor() {
    this.made = [];
    this.true = { createElement: document.createElement };
    for (const name of Ledger.LISTS) {
      this.true[name] = globalThis[name];
      globalThis[name] = new Proxy(this.true[name], {
        construct: (type, given, as) => this.note(Reflect.construct(type, given, as)),
      });
    }
    document.createElement = (...given) => {
      const one = this.true.createElement.apply(document, given);
      return one instanceof HTMLCanvasElement ? this.note(one) : one;
    };
  }

  note(one) {
    this.made.push(new WeakRef(one.data?.buffer ?? one.buffer ?? one));
    return one;
  }

  // The megabytes still held. What was let go of is swept up until nothing more goes: a busy computer needs more rounds.
  async held() {
    for (let [n, before] = [0, Infinity]; n < 3 || this.made.length < before; n += 1) {
      before = this.made.length;
      await new Promise((done) => setTimeout(done));
      gc();
      this.made = this.made.filter((ref) => ref.deref() !== undefined);
    }
    const all = [...new Set(this.made.map((ref) => ref.deref()))];
    return all.reduce((sum, one) => sum + (one.byteLength ?? one.width * one.height * 4), 0) / 1e6;
  }

  end() {
    document.createElement = this.true.createElement;
    for (const name of Ledger.LISTS) globalThis[name] = this.true[name];
  }
}

// Every way through the book: in each language by day, then in the evening.
const PASSES = [false, true].flatMap((evening) => Book.langs.map((lang) => ({ lang, evening })));
// On the way the memory is weighed at every fifth page only, as a sweep takes longer than the page itself. Each way weighs
// other pages, and all ways together weigh every one.
const WEIGHED = 5;
const weighs = (pass, places, n) => BOOK.pages.indexOf(nameAt(places, n)) % WEIGHED === PASSES.indexOf(pass) % WEIGHED;

test("the ways through the book weigh every page", ["wide", "phone"], async () => {
  for (const { id } of document.querySelectorAll("body > article")) {
    await opened({ at: `#${id}-title` });
    const { places } = Book.reader.scene;
    const left = places.slice(1).filter((_, n) => !PASSES.some((pass) => weighs(pass, places, n + 1)));
    same(left, [], `${id}: the places nobody weighs`);
  }
});

// Leafs through every place in the language `lang` by both lamps, hardly waiting anywhere, and then lets the book rest;
// it is opened in the language before. Gives the most megabytes on the way, those at the end, and those of a book drawn
// anew while it is closed.
async function leafThrough(lang) {
  Book.leave();
  emptyStock();
  const ledger = new Ledger();
  try {
    const before = Book.langs[(Book.langs.indexOf(lang) + 1) % Book.langs.length];
    const { clock, rest } = await opened({ at: `#${before}-title`, live: true, evening: false });
    rest();
    Book.speak(lang);
    const way = [];
    for (const pass of PASSES.filter((one) => one.lang === lang)) {
      if (Book.reader.wishes.evening !== pass.evening) Book.lamp();
      pressKey("Home");
      const { places } = Book.reader.scene;
      for (let n = 1; n < places.length; n += 1) {
        if (weighs(pass, places, n)) way.push(await ledger.held());
        pressKey("PageDown");
        clock.tick(n % 3 === 0 ? 1200 : 250);
      }
    }
    rest();
    const last = await ledger.held();
    pressKey("Escape");
    rest();
    Book.lamp();
    rest();
    return { most: Math.max(...way), last, closed: await ledger.held() };
  } finally {
    ledger.end();
  }
}

// The most megabytes at rest, by window; on the way it may be twice that.
const MEMORY = { wide: 120, big: 220, phone: 150 };

for (const [room, most] of Object.entries(MEMORY)) {
  // A page of its own for each language, as the way through all is longer than one answer may take.
  for (const lang of Book.langs) {
    test("the pictures' memory stays small, however far one leafs", ownRooms(`memory-${lang}`, [room]), async () => {
      const { last, most: way, closed } = await leafThrough(lang);
      const told = [last, closed, way].map((mb) => mb.toFixed(0));
      holds(Math.max(last, closed) <= most && way <= most * 2, `${told[0]} MB open, ${told[1]} closed and ${told[2]} on the way, of ${most} at rest and ${most * 2}`);
    });
  }
}
