// Every way to move through the book, by a click and by a key.

const BOTH = ["wide", "phone"];

test("a click on the closed book opens it, and its endpapers turn to the title page", EVERY, async () => {
  const { rest, view } = await opened();
  same(view(), { kind: "closed" });
  const { layout } = Book.reader.scene;
  clickAt(layout.closed.x + 120, layout.closed.y + 120);
  same(view().kind, "opening");
  rest();
  same([view(), lying().includes("title")], [{ kind: "open", at: 1 }, true]);
});

test("a click on the outer part of a page turns it, and so do its corners", EVERY, async () => {
  for (const lang of ["en", "ar"]) {
    const { rest, view } = await opened({ at: `#${lang}-words` });
    const { layout, rtl, room } = Book.reader.scene;
    const { at } = view();
    const { wide, high } = LOOK.page;
    const out = rtl ? -1 : 1;
    const next = [layout.fold + out * (wide - 12), layout.top + high - 12];
    const back = room.single ? [layout.fold + out * 12, next[1]] : [layout.fold - out * (wide - 12), next[1]];
    for (const [[x, y], to] of [[next, at + 1], [back, at], [[next[0] - out * 70, y0(layout)], at + 1]]) {
      clickAt(x, y);
      same(view().kind, "turning");
      rest();
      same(view(), { kind: "open", at: to }, lang);
    }
  }
});
const y0 = (layout) => layout.top + LOOK.page.high * 0.72;

test("each key moves the book, and the arrows follow the side it opens to", BOTH, async () => {
  for (const lang of ["en", "ar"]) {
    const { rest, view } = await opened({ at: `#${lang}` });
    const last = Book.reader.machine.count - 1;
    const [on, off] = lang === "ar" ? ["ArrowLeft", "ArrowRight"] : ["ArrowRight", "ArrowLeft"];
    const row = [["Enter", 1], [on, 2], ["PageDown", 3], ["ArrowDown", 4], ["Enter", 5], [off, 4], ["PageUp", 3], ["ArrowUp", 2], ["End", last], ["Home", 1]];
    for (const [key, at] of row) {
      pressKey(key);
      rest();
      same(view(), { kind: "open", at }, `${lang}, after ${key}`);
    }
    pressKey("Escape");
    rest();
    same(view(), { kind: "closed" });
  }
});

test("at the last page there is no next one, and before the first the book closes", BOTH, async () => {
  const { rest, view } = await opened({ at: "#en-about" });
  pressKey("End");
  rest();
  const at = view();
  pressKey("PageDown");
  rest();
  same(view(), at);
  holds(Book.reader.scene.areas.next.hidden, "the last page can be turned");
  pressKey("Home");
  rest();
  for (const want of [{ kind: "open", at: 0 }, { kind: "closed" }]) {
    pressKey("PageUp");
    rest();
    same(view(), want);
  }
});

test("a second click while a leaf turns finishes that turn and begins the next", BOTH, async () => {
  const { clock, rest, view } = await opened({ at: "#en-start" });
  const { at } = view();
  clickOn("[data-do=next]");
  clock.tick(300);
  same([view().kind, view().to], ["turning", at + 1]);
  clickOn("[data-do=next]");
  same([view().kind, view().to, view().from], ["turning", at + 2, at + 1]);
  rest();
  same(view(), { kind: "open", at: at + 2 });
});

test("the contents and the notches lead to their sections, both ways, in time", EVERY, async () => {
  const { clock, rest, view } = await opened({ at: "#en-contents" });
  clickOn('.contents a[href="#en-copies"]');
  same(view().kind, "turning");
  clock.tick(TIMES.jump + 100);
  same([view().kind, lying().includes("copies")], ["open", true]);
  const { places } = Book.reader.scene;
  const before = places[1].start.names.length > 0 ? "start" : null;
  const notch = document.querySelector(`.notches a[href="#en-${before ?? "fill"}"]`);
  const box = notch.getBoundingClientRect();
  document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2).click();
  rest();
  holds(lying().includes(before ?? "fill"), `the notch led to ${lying()}`);
});

test("with less motion a page changes at once", ["wide-still", "phone-still"], async () => {
  // The wish comes from the system's own setting, which this room's browser has.
  const { clock, view } = await opened({ at: "#en-start" });
  same(Book.reader.wishes.still, true, "the wish for less motion");
  const { at } = view();
  pressKey("PageDown");
  same(view(), { kind: "open", at: at + 1 });
  clock.tick(HandClock.FRAME);
  holds(!lying().includes("start"), `one still sees ${lying()}`);
  holds(Book.reader.scene.stage.canvas.hidden, "a leaf is on its way");
});

test("Arabic turns the other way: its leaf comes from the left", ["wide", "phone"], async () => {
  const turned = [];
  for (const lang of ["en", "ar"]) {
    const { clock } = await opened({ at: `#${lang}-start` });
    pressKey("PageDown");
    clock.tick(TIMES.turn * 0.25);
    const { image, left, s } = Book.reader.scene.stage.box;
    turned.push(middleOf(image) / s + left / s - Book.reader.scene.layout.fold);
  }
  holds(turned[0] > 0 && turned[1] < 0, `the leaves are at ${turned}`);
});

test("a leaf is seen in the window's page from the first part of its turn to the last", BOTH, async () => {
  for (const [key, first, last] of [["PageDown", 0.1, 0.75], ["PageUp", 0.2, 0.9]]) {
    const { clock } = await opened({ at: "#en-mouse" });
    pressKey(key);
    clock.tick(HandClock.FRAME);
    for (const t of [first, last]) {
      const { scene } = Book.reader;
      const view = Book.reader.machine.view(0);
      scene.show({ ...view, t });
      const { data } = scene.stage.box.image;
      let solid = 0;
      for (let i = 3; i < data.length; i += 4 * 97) solid += data[i] > 250;
      holds(solid > data.length / 4 / 97 / 100, `${key}: no leaf at ${t}`);
    }
  }
});

// The mean column of what is solid in a picture.
function middleOf({ data, width }) {
  let [sum, count] = [0, 0];
  for (let i = 3; i < data.length; i += 4 * 97) {
    if (data[i] < 250) continue;
    sum += ((i - 3) / 4) % width;
    count += 1;
  }
  return sum / count;
}
