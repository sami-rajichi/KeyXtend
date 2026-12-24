// Older browsers, and faults nobody thought of: the reader gets the book, or the plain text with nothing over it.

// What browsers learned after iOS 15 and Firefox 115, by who has it.
const NEWER = [
  [Array.prototype, "at", "findLast", "findLastIndex", "group", "toReversed", "toSorted", "toSpliced", "with"],
  [String.prototype, "at", "isWellFormed", "replaceAll"],
  [Object, "groupBy", "hasOwn"],
  [Promise, "try", "withResolvers"],
  [globalThis, "OffscreenCanvas", "requestIdleCallback", "scheduler", "structuredClone"],
  [CanvasRenderingContext2D.prototype, "conicGradient", "createConicGradient", "filter", "letterSpacing", "reset", "roundRect"],
  [TextMetrics.prototype, "fontBoundingBoxAscent", "fontBoundingBoxDescent"],
  [Element.prototype, "checkVisibility", "setHTML"],
];

// Does `run` in a browser that has none of them.
async function asOlder(run) {
  const gone = NEWER.flatMap(([who, ...names]) => names.map((name) => [who, name, Object.getOwnPropertyDescriptor(who, name)])).filter(([, , was]) => was);
  for (const [who, name] of gone) delete who[name];
  try {
    await run();
  } finally {
    for (const [who, name, was] of gone) Object.defineProperty(who, name, was);
  }
}

test("a browser of 2021 shows the same book", ["wide", "phone"], async () => {
  await Book.ready;
  await asOlder(async () => {
    Book.leave();
    emptyStock();
    const { rest } = await opened({ live: true });
    rest();
    for (const key of ["Enter", "PageDown", "End", "PageUp", "Home", "Escape", "Enter"]) {
      pressKey(key);
      rest();
    }
    clickOn("[data-key=lamp]");
    Book.speak("ar");
    Book.reader.go("mouse-menu");
    rest();
    const { scene, machine } = Book.reader;
    const words = ["start", "end"].flatMap((side) => scene.pages.wordsAt(machine.at, side));
    holds(words.length > 0 && words.every(({ x, y }) => Number.isFinite(x) && Number.isFinite(y)), "a word of the leaf has no place");
  });
  same(stale(), 0, "the count of points that differ from a new browser's picture");
});

test("the page says where letters stand as the pen does", ["wide", "tiny"], async () => {
  await opened({ at: "#ar-start" });
  Book.speak("fr");
  FEET.clear();
  pressKey("PageDown");
  const pen = canvasOf(1, 1).getContext("2d");
  holds(FEET.size > 2, "no font was read");
  for (const [font, foot] of FEET) {
    pen.font = font;
    const { fontBoundingBoxAscent: up, fontBoundingBoxDescent: down } = pen.measureText("x");
    holds(Math.abs((up - down) / 2 - foot) < 0.6, `${font}: ${foot} on the page, ${(up - down) / 2} by the pen`);
  }
});

// Fails unless the plain text is there at the page `name`, alone and readable, after the test's own fault.
function plainAfterFault(name) {
  const { fault, plain, reader, hand } = Book;
  Book.fault = null;
  same([plain, fault?.message, reader, hand], [true, FAULT, null, null], "the book after the fault");
  same(document.querySelectorAll("canvas, .notches").length, 0, "the count of the book's parts on the page");
  same([...document.querySelectorAll("[data-do=book], .here, .keys")].filter((one) => !one.hidden).length, 0, "the count of keys that lead nowhere");
  same([document.body.matches(".plain:not(.book)"), document.querySelector(".now").lang], [true, "fr"]);
  if (name) same(document.activeElement.dataset.page, name, "the page with the focus");
  const box = document.querySelector("#fr .lead").getBoundingClientRect();
  holds(box.width > 0 && getComputedStyle(document.body).overflow !== "hidden", "the text cannot be read");
  // What needs no book works.
  type("clic droit");
  same([document.querySelectorAll("#fr .contents .pages").length > 0, isSeen(Book.reading.find) || innerWidth < 960], [true, true], "the outline and its field");
}

const FAULT = "a test's own fault";
const fail = () => {
  throw new Error(FAULT);
};

// Where a fault can happen: what is done first, how it is thrown, and the page the reader was on.
const FAULTS = {
  "a frame of a turn": ({ clock }) => {
    pressKey("PageDown");
    clock.tick(250);
    Book.reader.scene.stage.leaf = fail;
    clock.tick(HandClock.FRAME);
  },
  "an errand": ({ clock }) => {
    Book.reader.errands.ask({ next: fail });
    clock.tick(5000);
  },
  "a click": () => {
    Book.reader.scene.cards.turn = fail;
    document.querySelector(".now [data-key=windows]").click();
  },
  "a new lamp": () => {
    Book.reader.scene.remove = fail;
    document.querySelector(".now [data-key=lamp]").click();
  },
};

for (const [where, begin] of Object.entries(FAULTS)) {
  test(`a fault in ${where} gives the plain text at the reader's page`, ["wide"], async () => {
    begin(await opened({ at: "#fr-start", live: true }));
    plainAfterFault("start");
    await opened();
  });
}

test("a book that fails to come back from the plain text leaves the reader at their page", ["wide"], async () => {
  const { address } = await opened({ at: "#fr-voice", live: true });
  const { open } = Ground.prototype;
  clickOn("[data-key=plain]");
  Ground.prototype.open = fail;
  try {
    document.querySelector("#fr [data-do=book]").click();
    plainAfterFault("voice");
    same(address.now, "#fr-voice", "the address");
  } finally {
    Ground.prototype.open = open;
  }
  await opened();
});

test("a fault at the start gives the plain text", ["wide"], async () => {
  const { look } = Book;
  const { closed } = Ground.prototype;
  Book.leave();
  Ground.prototype.closed = fail;
  history.replaceState(null, "", "#fr");
  try {
    Book.open(Promise.resolve(look));
    await Book.ready.catch(() => {});
    plainAfterFault(null);
  } finally {
    Ground.prototype.closed = closed;
    history.replaceState(null, "", location.pathname);
    Book.open(Promise.resolve(look));
  }
  await Book.ready;
});
