// The note that says how one turns the pages, and the two halves of the book it speaks of.

const DESK = "desk";
const noteNow = () => document.querySelector(".now [data-do=note]");
// Whether one can see the note, and not one that is on its way out.
const noteSeen = () => noteNow().checkVisibility({ visibilityProperty: true });

// The boxes of what the note may not hide at the place at hand, each with its name, in units of the room.
function besideNote() {
  const { scene, machine } = Book.reader;
  const { room, layout } = scene;
  const things = targets().filter(({ one }) => !["note", "open", "next", "back"].includes(one.dataset.do)).map(({ one, name }) => ({ name, ...one.getBoundingClientRect().toJSON() }));
  const pictures = [...document.querySelectorAll(".now .page:not([hidden]) :is(img, canvas), .plate")].map((one) => ({ name: one.className, ...one.getBoundingClientRect().toJSON() }));
  const all = [...things, ...pictures].map((one) => ({ name: one.name, left: one.left / room.u, right: one.right / room.u, top: one.top / room.u, bottom: one.bottom / room.u }));
  // A plate's picture has room for its shadow.
  const plates = Object.values(scene.keys.sizes).map(({ wide, high }, n) => {
    const [x, y] = layout.plates[scene.shut ? "closed" : "open"][["systems", "tools"][n]];
    return { name: "a plate", left: x, right: x + wide, top: y - PLATE.high * LOOK.lean, bottom: y + high };
  });
  const seen = [...all.filter(({ name }) => name !== "plate"), ...plates];
  if (machine.closed) return [...seen, ...onCover()];
  return [...seen, ...[...document.querySelectorAll(".now .page:not([hidden])")].flatMap((page) => linesIn(page, room.u)).map(({ words, ...box }) => ({ name: words, ...box }))];
}

// The boxes of the icon and the words on the closed book's cover.
function onCover() {
  const { layout, rtl, words } = Book.reader.scene;
  const { cover } = LOOK;
  const top = layout.closed.y - closedHigh() * LOOK.lean;
  const at = coverPlaces(rtl, layout.closed.x, closedSize()[0]);
  const pen = canvasOf(1, 1).getContext("2d");
  const line = (text, { y, size }, font) => {
    pen.font = `${font.weight} ${size}px ${font.name}`;
    const wide = pen.measureText(text).width;
    return { name: text, left: rtl ? at.words - wide : at.words, right: rtl ? at.words : at.words + wide, top: top + y - size * 0.8, bottom: top + y + size * 0.25 };
  };
  return [
    { name: "the icon", left: at.icon, right: at.icon + cover.stamp, top: top + cover.top, bottom: top + cover.top + cover.stamp },
    line(words.name, cover.name, { weight: 500, name: "Rubik" }), line(words.line, { ...cover.line, size: cover.line.size * words.scale }, { weight: 400, name: words.font }),
  ];
}

// The note's paper with its tape, in units of the room.
function notePaper() {
  const { u } = Book.reader.scene.room;
  const { left, right, top, bottom } = noteNow().getBoundingClientRect();
  return { left: left / u, right: right / u, top: top / u, bottom: bottom / u };
}

// Fails unless the note is seen whole in the window and hides nothing one reads or clicks.
function noteLiesFree(where) {
  holds(noteSeen(), `${where}: there is no note`);
  const { room } = Book.reader.scene;
  const note = notePaper();
  holds(note.left >= 0 && note.top >= 0 && note.right <= room.wide && note.bottom <= room.high, `${where}: the note leaves the window: ${JSON.stringify(note)}`);
  for (const { name, ...box } of besideNote()) holds(gapOf(note, box) >= 0, `${where}: the note lies ${(-gapOf(note, box)).toFixed(1)} over “${name}”`);
}

test("the note about turning lies free beside the closed book, and beside or on the first page after the cover", ownRooms(DESK, SIZES), async () => {
  for (const lang of Book.langs) {
    const { rest } = await opened({ at: `#${lang}`, evening: lang === "fr" });
    noteLiesFree(`${lang}, closed`);
    pressKey("Enter");
    rest();
    same(lying().includes("title"), true, "the first page");
    noteLiesFree(`${lang}, the title page`);
  }
});

test("beside the open book the note hides nothing at any place; where a page lies alone only the first one has it", ownRooms(DESK, SIZES), async () => {
  for (const lang of Book.langs) {
    await opened({ at: `#${lang}-title` });
    const { scene } = Book.reader;
    const { single } = scene.room;
    scene.places.forEach((_, n) => {
      scene.show({ kind: "open", at: n });
      scene.areas.show({ kind: "open", at: n });
      if (single) same(noteSeen(), n === 1, `${lang}, place ${n}: the note is there`);
      else noteLiesFree(`${lang}, place ${n}`);
    });
  }
});

test("the note says the sentence of its window, and its words stay on its paper and stand out", ownRooms(DESK, SIZES), async () => {
  for (const [lang, evening] of Book.langs.flatMap((one) => [[one, false], [one, true]])) {
    await opened({ at: `#${lang}`, evening });
    const { note, room } = Book.reader.scene;
    const { note: whole_, alone } = noteNow().dataset;
    same(note.form.lines.map(({ words }) => words).join(" "), room.single ? alone : whole_, `${lang}: the sentence`);
    const { wide, high, inner } = note.form;
    holds(note.form.lines.every(({ wide: long }) => long <= inner), `${lang}: a line is longer than ${inner}`);
    holds(note.form.lines.length <= 6 && high < wide * 1.5, `${lang}: ${note.form.lines.length} lines on ${wide}×${high}`);
    const { x, y } = note.form.lines[0];
    const from = { center: x - 30, left: x, right: x - 60 }[note.form.align];
    const found = printContrast(noteNow().querySelector("canvas"), [note.middle.x + from - wide / 2, note.middle.y + y - high / 2 - 14, 60, 18].map((v) => v * room.s));
    holds(found >= LEAST, `${lang}: the words have ${found.toFixed(2)}`);
  }
});

test("a click on a half turns the page and takes the note away, also for the next lamp, language and window", ownRooms(DESK, BOTH), async () => {
  for (const turn of ["next", "back"]) {
    const { rest } = await opened({ at: "#en-title" });
    same(noteSeen(), true, "the note before");
    clickOn(`[data-do=${turn}]`);
    same([noteNow().classList.contains("gone"), Book.reader.wishes.note], [true, false], `after ${turn}`);
    rest();
    pressKey("Home");
    rest();
    document.querySelector(".now [data-key=lamp]").click();
    same(noteSeen(), false, "with another lamp");
    Book.speak("ar");
    same(noteSeen(), false, "in another language");
    clickOn("[data-key=plain]");
    document.querySelector("#ar [data-do=book]").click();
    same(noteSeen(), false, "after the plain text");
  }
  await opened({ at: "#en-title" });
  same(noteSeen(), true, "at the next visit");
});

test("the note stays while the reader opens the book or uses a key, and a click on it takes it away", ownRooms(DESK, BOTH), async () => {
  const { rest, view } = await opened();
  clickAt(...Object.values(middleOfCover()));
  rest();
  pressKey("PageDown");
  rest();
  pressKey("PageUp");
  rest();
  same([view(), noteSeen()], [{ kind: "open", at: 1 }, true]);
  clickOn("[data-do=note]");
  same([view(), noteNow().classList.contains("gone"), Book.reader.wishes.note], [{ kind: "open", at: 1 }, true, false]);
});
const middleOfCover = () => {
  const { closed } = Book.reader.scene.layout;
  const [wide, high] = closedSize();
  return { x: closed.x + wide / 2, y: closed.y + high / 2 };
};

test("with less motion the note goes at once", ["wide-desk-still", "phone-desk-still"], async () => {
  await opened({ at: "#en-title" });
  clickOn("[data-do=note]");
  same([noteSeen(), document.getAnimations().length], [false, 0]);
});

test("the note is for the eye alone: nobody hears it and no key stops at it", ownRooms(DESK, EVERY), async () => {
  await opened({ at: "#en" });
  same([noteNow().getAttribute("aria-hidden"), noteNow().tabIndex], ["true", -1]);
});

// The marks on the halves that a pointer shows, by the style's own rules.
const markOf = (turn, part) => getComputedStyle(document.querySelector(`.now [data-do=${turn}]`), part);

test("a click anywhere on a page's half turns it: the note is true", ownRooms(DESK, EVERY), async () => {
  for (const lang of ["en", "ar"]) {
    const { rest, view } = await opened({ at: `#${lang}-words` });
    const { layout, rtl, room } = Book.reader.scene;
    const { at } = view();
    const out = rtl ? -1 : 1;
    const { wide, high } = LOOK.page;
    const [near, far] = room.single ? [[wide * 0.53, wide * 0.8], [wide * 0.06, wide * 0.47]] : [[6, wide * 0.8], [-6, -wide * 0.8]];
    for (const [places, from, to] of [[near, at, at + 1], [far, at + 1, at]]) {
      for (const x of places) {
        Book.reader.ask({ to: from });
        rest();
        clickAt(layout.fold + out * x, layout.top + high * 0.86);
        rest();
        same(view().at, to, `${lang}: after a click ${x.toFixed(0)} from the fold`);
      }
    }
  }
});

test("a pointer on a half sees a round arrow at its outer lower corner, clear of the page's number", ownRooms(DESK, ["wide", "big", "small"]), async () => {
  for (const lang of ["en", "ar"]) {
    await opened({ at: `#${lang}-words` });
    const { room, rtl } = Book.reader.scene;
    const folios = [...document.querySelectorAll(".now .page:not([hidden]) .folio")].flatMap((one) => linesIn(one, 1));
    for (const turn of ["next", "back"]) {
      const area = document.querySelector(`.now [data-do=${turn}]`).getBoundingClientRect();
      const mark = markOf(turn, "::before");
      const [wide, bottom, right, left] = [mark.width, mark.bottom, mark.right, mark.left].map(parseFloat);
      const disc = { left: area.left + left, right: area.right - right, top: area.bottom - bottom - wide, bottom: area.bottom - bottom };
      const outer = (turn === "next") !== rtl ? innerWidth - disc.right : disc.left;
      holds(wide >= 24 && Math.abs(disc.right - disc.left - wide) < 1, `${lang}, ${turn}: the arrow is ${wide} wide`);
      holds(outer < innerWidth / 5, `${lang}, ${turn}: the arrow is at the inner side`);
      for (const folio of folios) holds(gapOf(disc, folio) > 2 * room.u, `${lang}, ${turn}: the arrow is ${gapOf(disc, folio).toFixed(1)} from “${folio.words}”`);
      for (const notch of document.querySelectorAll(".notches a")) holds(gapOf(disc, notch.getBoundingClientRect()) > 0, `${lang}, ${turn}: the arrow lies on a notch`);
      same([mark.opacity, markOf(turn, "::after").opacity], ["0", "0"], "seen without a pointer");
    }
  }
});

test("only a pointer that can hover gets the round arrow", ["wide-desk"], () => {
  const inside = mediaRules().flatMap((rule) => [...rule.cssRules]).filter((rule) => rule instanceof CSSMediaRule);
  const rules = inside.filter((rule) => rule.media.mediaText.includes("hover: hover")).flatMap((rule) => [...rule.cssRules]);
  holds(rules.some((rule) => rule.selectorText.includes('[data-do="next"]') && rule.selectorText.includes(":hover")), "no rule shows it");
});

test("a click beside a card on a page puts the card away and turns nothing", ownRooms(DESK, BOTH), async () => {
  const { view } = await opened({ at: "#en-words" });
  const was = view();
  clickOn("[data-key=windows]");
  document.querySelector(".now [data-do=back]").click();
  same([document.querySelector(".now [data-card=windows]").hidden, view()], [true, was]);
});
