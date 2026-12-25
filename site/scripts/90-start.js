// Starts the book once the page is there, and changes what the reader asks for beside its pages.

const Book = {
  // The page is the reading page now, and no book; and the fault that made it so, if there was one.
  plain: false,
  reading: null,
  fault: null,
  langs: [...document.querySelectorAll("body > article")].map((article) => article.lang),
  address: ADDRESS,

  // Lays the book on its desk once what it is drawn with is `found`; a test waits until it is `ready`. Where that fails
  // the reading page is there.
  open(found) {
    Book.ready = found.then((look) => {
      Book.look = look;
      Book.start();
    });
    Book.ready.catch(Book.fail);
  },

  // Lays the book on its desk, and puts away the one before. `tools` are the clock, the ribbon and the address; a test
  // brings its own.
  start(wishes = {}, tools = {}) {
    Book.leave();
    const ribbon = tools.ribbon ?? new Ribbon();
    const address = tools.address ?? ADDRESS;
    Book.address = address;
    const here = readAddress(address.get(), Book.langs);
    const last = readAddress(ribbon.get(), Book.langs);
    const all = {
      lang: here?.lang ?? last?.lang ?? languageAsked(Book.langs), evening: SYSTEM_LAMP.matches, still: matchMedia("(prefers-reduced-motion: reduce)").matches, sound: false, pace: 0, note: true, ...wishes,
    };
    const parts = { clock: safeClock(tools.clock ?? CLOCK), ribbon, address, sound: tools.sound ?? new BookSound() };
    Book.own = wishes.evening !== undefined;
    for (const page of document.querySelectorAll("[data-page]:not([hidden])")) page.hidden = true;
    Book.reader = new Reader(Book.look, all, parts, { at: here?.name, last: last?.name });
    Book.hand = new Hand(Book);
  },

  leave() {
    Book.hand?.leave();
    Book.reader?.remove();
    Book.reading?.leave();
    if (Book.plain) barePage();
    Object.assign(Book, { hand: null, reader: null, reading: null, plain: false });
  },

  // Goes where the address `text` leads, as the reader wrote it or went back to it.
  follow(text) {
    const to = readAddress(text, Book.langs);
    if (!to) return;
    if (Book.plain) return Book.reading?.turnTo(to);
    Book.speak(to.lang);
    if (to.name) Book.reader.go(to.name, false);
    else Book.reader.ask("close");
  },

  // Shows the book in the language `lang`.
  speak(lang) {
    if (lang !== Book.reader.wishes.lang) Book.change({ lang });
  },

  // Turns the evening lamp on or off; from now on it no longer follows the system.
  lamp() {
    Book.own = true;
    Book.change({ evening: !Book.reader.wishes.evening });
  },

  // The system's day or evening has come.
  dusk(evening) {
    if (!Book.own && Book.reader && evening !== Book.reader.wishes.evening) Book.change({ evening });
  },

  still(still) {
    if (!Book.reader) return;
    const { wishes, machine } = Book.reader;
    wishes.still = still;
    machine.still = still;
    if (still) machine.finish();
  },

  sounds() {
    const { sound, wishes } = Book.reader;
    sound.turn(!wishes.sound);
    Book.change({ sound: sound.on });
  },

  // Draws the book for the window's new size.
  fit() {
    if (!Book.reader || Book.plain) return;
    const { room } = Book.reader.scene;
    if (Math.abs(room.wide * room.u - innerWidth) < 1 && Math.abs(room.high * room.u - innerHeight) < 1 && room.sharp === devicePixelRatio) return;
    emptyStock();
    Book.change({});
  },

  change(wishes) {
    if (!Book.plain) return Book.reader.change(wishes);
    Object.assign(Book.reader.wishes, wishes);
    if ("evening" in wishes) Book.reading.light(wishes.evening);
    return undefined;
  },

  // Shows the reading page at the page `to`, else at the one the book lies open at, by the same lamp.
  read(to = null) {
    const { reader } = Book;
    const { article } = reader.scene;
    reader.land();
    const name = to ?? (reader.machine.closed ? null : reader.page);
    reader.remove();
    Book.plain = true;
    Book.readAt(article, name, reader.wishes.evening);
  },

  // Makes the reading page in the language of `article`, at the page `name`.
  readAt(article, name, evening) {
    plainPage(evening);
    Book.reading = new Reading(article, { look: Book.look, evening, back: Book.reader !== null });
    if (name || Book.reader) Book.reading.go(name);
  },

  // Lays the book back on the desk, at the page `name`, else at the one the reader went to last.
  lift(name) {
    const { wishes, clock, ribbon, address, sound } = Book.reader;
    const { own } = Book;
    if (name) address.set(addressOf(Book.reading.article.lang, name), true);
    const lang = readAddress(address.get(), Book.langs)?.lang ?? wishes.lang;
    Book.start({ ...wishes, lang }, { clock, ribbon, address, sound });
    Book.own = own;
  },

  // A fault: the reader gets the reading page at the page they were on, or the one the address names, without a way back
  // to a book that does not work.
  fail(why) {
    console.error(why);
    const { reader, hand, reading } = Book;
    hand?.leave();
    reading?.leave();
    const at = reader
      ? { lang: reader.wishes.lang, name: reader.machine.closed ? null : reader.page }
      : (readAddress(Book.address.get(), Book.langs) ?? { lang: languageAsked(Book.langs), name: null });
    if (reader) Object.assign(reader, { scene: null });
    reader?.errands.clear();
    clearDesk();
    Object.assign(Book, { hand: null, reader: null, reading: null, plain: true, fault: why });
    const article = document.getElementById(at.lang);
    takeUp(article);
    Book.readAt(article, at.name, reader?.wishes.evening ?? SYSTEM_LAMP.matches);
  },
};

// The page's language that the reader's browser prefers, else the first.
function languageAsked(langs) {
  const wanted = navigator.languages.map((tag) => tag.split("-")[0]);
  return wanted.find((lang) => langs.includes(lang)) ?? langs[0];
}

// Without a book nobody else hears the system's lamp.
SYSTEM_LAMP.addEventListener("change", ({ matches }) => {
  if (Book.plain && !Book.reader) Book.reading?.light(matches);
});

Book.open(given());
