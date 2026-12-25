// What `cargo xtask site speed` measures, each in a freshly opened page, and the most its median may be, in milliseconds.

const MOST = {
  opens: { wide: 1000, big: 1500 },
  moves: { wide: 100, big: 100 },
  // The key Search brings a whole page with all its cards, which is more than what a key does in the book.
  page: { wide: 200, big: 200 },
  lamp: { wide: 500, big: 800 },
  // No picture of a turn between two lessons may be seen on its own.
  lesson: { wide: 33, big: null },
  // Only told: the table asks for no number here.
  told: { wide: null, big: null },
};

// Measures `name` in every window that has a most for it; `run` gives the milliseconds.
function speed(name, most, run) {
  for (const room of Object.keys(most)) {
    Tests.all.speed.push({ name, room, run: async () => [{ name, value: await run(), most: most[room] }] });
  }
}

// Waits until what was just drawn is on the screen.
const painted = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
// Waits for the next picture, with all that is drawn for it.
const nextFrame = () => new Promise((done) => requestAnimationFrame(() => setTimeout(done)));
// Waits until the book rests and all errands are done.
async function atRest() {
  const { reader } = Book;
  while (reader.turns || reader.errands.list.length > 0) await nextFrame();
}

// Lays the closed book on the desk again, as it is at a first visit.
function start() {
  history.replaceState(null, "", location.pathname);
  localStorage.removeItem(RIBBON);
  Book.start({ lang: "en", evening: false });
}

// Clicks what `name` does, and gives the time until the first moving picture. A click that moves nothing is a fault.
async function clicked(name) {
  const from = performance.now();
  document.querySelector(`.now [data-do="${name}"]`).click();
  await nextFrame();
  const took = performance.now() - from;
  const { machine, scene } = Book.reader;
  holds(machine.moves.length > 0 && !scene.stage.canvas.hidden, `“${name}” moved nothing`);
  return took;
}

speed("from opening the file to the closed book", MOST.opens, async () => {
  await Book.ready;
  await painted();
  return performance.now();
});

// No hand is faster than this, in milliseconds, once the eye has seen the book.
const HAND = 150;

speed("from a click on the closed book to its first moving picture, at once", MOST.moves, async () => {
  await Book.ready;
  await painted();
  await new Promise((done) => setTimeout(done, HAND));
  return clicked("open");
});

speed("the same, after a second or two", MOST.moves, async () => {
  await atRest();
  start();
  await atRest();
  return clicked("open");
});

speed("from a click on a page to its first moving picture, at once", MOST.moves, async () => {
  Book.reader.machine.finish();
  while (Book.reader.turns) await nextFrame();
  same(Book.reader.machine.view(0), { kind: "open", at: 1 }, "the opened book");
  return clicked("next");
});

speed("the same, after the book was read", MOST.moves, async () => {
  await atRest();
  return clicked("next");
});

// How long each picture of the move that `name` begins took.
async function pictures(name) {
  await atRest();
  const { at, closed } = Book.reader.machine;
  await clicked(name);
  const took = [];
  for (let last = performance.now(); Book.reader.turns; ) {
    await nextFrame();
    const now = performance.now();
    took.push(now - last);
    last = now;
  }
  const { machine } = Book.reader;
  holds(took.length > 5 && (machine.at !== at || machine.closed !== closed), `“${name}” took ${took.length} pictures and led nowhere`);
  return took;
}

// What a turn's pictures may take before the eye sees them one by one.
const SLOW = 33;
let turn = [];
speed("the slowest picture of a turn", MOST.told, async () => Math.max(...(turn = await pictures("next"))));
speed(`pictures of that turn over ${SLOW} ms`, MOST.told, async () => turn.filter((ms) => ms > SLOW).length);
speed("the mean picture of that turn", MOST.told, async () => turn.reduce((sum, ms) => sum + ms, 0) / turn.length);

// A lesson holds more than any other page: large pictures and their numbers.
speed("from a click on a lesson to its first moving picture", MOST.moves, async () => {
  await atRest();
  Book.reader.go("mouse-menu");
  await atRest();
  return clicked("next");
});
speed("the slowest picture of a turn to a lesson", MOST.lesson, async () => {
  await atRest();
  Book.reader.go("mouse-how");
  return Math.max(...(turn = await pictures("next")));
});
speed("the mean picture of that turn to a lesson", MOST.told, async () => turn.reduce((sum, ms) => sum + ms, 0) / turn.length);

// Changes the reader's `wishes` and gives the time until all of it is seen. A change that is there already is a fault.
async function changed(wishes) {
  await atRest();
  const { scene, wishes: before } = Book.reader;
  for (const [name, value] of Object.entries(wishes)) holds(before[name] !== value, `the ${name} was ${value} before`);
  const from = performance.now();
  Book.reader.change(wishes);
  await nextFrame();
  const took = performance.now() - from;
  holds(Book.reader.scene !== scene && !Book.reader.turns, "nothing was drawn anew, or the book moves");
  return took;
}

speed("changing the lamp over the open book", MOST.lamp, () => changed({ evening: true }));
speed("changing it back", MOST.lamp, () => changed({ evening: false }));
speed("changing the language to French", MOST.lamp, () => changed({ lang: "fr" }));
speed("changing the language to Arabic", MOST.lamp, () => changed({ lang: "ar" }));
speed("changing the lamp over the closed book", MOST.lamp, async () => {
  await atRest();
  Book.reader.ask("close");
  await atRest();
  holds(Book.reader.machine.closed, "the book did not close");
  return changed({ evening: true });
});

speed("the slowest picture while the cover opens", MOST.told, async () => {
  start();
  turn = await pictures("open");
  localStorage.removeItem(RIBBON);
  return Math.max(...turn);
});
speed("the mean picture while the cover opens", MOST.told, async () => turn.reduce((sum, ms) => sum + ms, 0) / turn.length);

// Does `run` on the reading page and gives the time until one sees what it did.
async function onPage(run, then) {
  await painted();
  const from = performance.now();
  run();
  await nextFrame();
  const took = performance.now() - from;
  then();
  return took;
}

speed("from a click on the key Search to its page", MOST.page, async () => {
  Book.reader.go("mouse-menu");
  await atRest();
  return onPage(() => document.querySelector(".now [data-key=plain]").click(), () => holds(Book.plain && isSeen(document.querySelector("#en-mouse-menu")), "the page is not there"));
});
speed("from the first letter in its field to what is found", MOST.moves, () => onPage(() => type("c"), () => holds(told() !== "", "nothing is told")));
speed("from the letters after it to what is found", MOST.moves, () => onPage(() => type("click"), () => holds(foundMarks().length > 100, "nothing is marked")));
speed("changing the language of that page", MOST.lamp, () => onPage(() => Book.follow("#ar"), () => holds(isSeen(document.getElementById("ar")), "the page is not Arabic")));
speed("from a click on a card's way to its page in the book", MOST.told, () => onPage(() => document.querySelector("#ar .here[value=voice]").click(), () => holds(lying().includes("voice"), "the book is not there")));
