// What the reader or the system changes while the book moves.

// Runs `run` in a window of `wide` and `high` pixels, as far as the page can tell.
function inWindow(wide, high, run) {
  const sizes = Object.entries({ innerWidth: wide, innerHeight: high });
  const was = sizes.map(([name]) => Object.getOwnPropertyDescriptor(window, name));
  for (const [name, value] of sizes) Object.defineProperty(window, name, { value, configurable: true });
  try {
    run();
  } finally {
    sizes.forEach(([name], n) => Object.defineProperty(window, name, was[n]));
  }
}

// The changes, each with the language it leaves.
const CHANGES = {
  "the lamp's key": () => document.querySelector(".now [data-key=lamp]").click(),
  "another language": () => document.querySelector('nav a[lang="ar"]').click(),
  "the sound's key": () => document.querySelector(".now [data-key=sound]").click(),
  "a smaller window": () => inWindow(innerWidth - 40, innerHeight - 20, Book.fit),
  "a window of another shape": () => inWindow(innerHeight, innerWidth, Book.fit),
  "the system's evening": () => {
    Book.own = false;
    Book.dusk(!Book.reader.wishes.evening);
  },
};

// The moves: where each begins, what begins it, and the page it leads to; null is the closed book.
const MOVES = {
  "a turn": ["#en-start", () => pressKey("PageDown"), () => nameAt(Book.reader.scene.places, Book.reader.machine.at)],
  "a far jump": ["#en-contents", () => clickOn('.contents a[href="#en-copies"]'), () => "copies"],
  "the opening": ["#en", () => pressKey("Enter"), () => "title"],
  "the closing": ["#en-mouse", () => pressKey("Escape"), () => null],
};

for (const [change, act] of Object.entries(CHANGES)) {
  test(`${change} in the middle of a move leaves the book where the move leads`, ownRooms("amid", ["wide", "phone"]), async () => {
    for (const [move, [at, begin, where]] of Object.entries(MOVES)) {
      const { clock, store, address, rest } = await opened({ at, live: true });
      rest();
      begin();
      const page = where();
      clock.tick(250);
      same(Book.reader.turns, true, `${move} is under way`);
      act();
      rest();
      const { wishes, machine } = Book.reader;
      const told = addressOf(wishes.lang, page);
      same([machine.closed, page === null || lying().includes(page)], [page === null, true], `${move}: where the book lies, with ${lying()}`);
      same(address.now, told, `${move}: the address`);
      if (page) same(store.all[RIBBON], told, `${move}: the ribbon`);
      const { dataset } = document.activeElement;
      same(page ? dataset.page : dataset.do, page ?? "open", `${move}: the focus`);
      same(stale(), 0, `${move}: the count of wrong points`);
    }
  });
}

test("the plain text comes at the page a move leads to", ["wide", "phone"], async () => {
  const { clock, address } = await opened({ at: "#en-contents", live: true });
  clickOn('.contents a[href="#en-copies"]');
  clock.tick(250);
  clickOn("[data-key=plain]");
  same([document.activeElement.dataset.page, address.now], ["copies", "#en-copies"]);
  document.querySelector("#en [data-do=book]").click();
  holds(lying().includes("copies"), `the book came back at ${lying()}`);
});

test("a move that cuts a jump short takes the reader to its own page", ["wide", "phone"], async () => {
  const { clock, rest, view, address } = await opened({ at: "#en-contents" });
  clickOn('.contents a[href="#en-copies"]');
  clock.tick(250);
  pressKey("PageDown");
  rest();
  const page = nameAt(Book.reader.scene.places, view().at);
  same([address.now, document.activeElement.dataset.page], [`#en-${page}`, page]);
});

test("less motion asked for in the middle of a turn ends it", ["wide"], async () => {
  const { clock, view } = await opened({ at: "#en-start" });
  pressKey("PageDown");
  clock.tick(250);
  Book.still(true);
  clock.tick(HandClock.FRAME);
  same([view().kind, Book.reader.scene.stage.canvas.hidden], ["open", true]);
});
