// How the window shows the book.

test("each window takes the shape that fits it", ["wide"], () => {
  const sizes = { "1366x768": "wide", "1920x1080": "wide", "3440x1440": "wide", "1024x768": "wide", "390x844": "upright", "768x1024": "upright", "844x390": "low", "667x375": "low" };
  const found = Object.keys(sizes).map((size) => [size, shapeFor(...size.split("x").map(Number)).shape]);
  same(Object.fromEntries(found), sizes);
});

test("the book, its plates and the desk fit the window and keep apart, both ways round", EVERY, async () => {
  await Book.ready;
  const { room, keys } = Book.reader.scene;
  const rows = keys.rows();
  const [systems, tools] = [padPlaces(rows.systems), padPlaces(rows.tools)];
  const [wide, high] = closedSize();
  const usual = layoutOf(room, systems, tools);
  for (const layout of [usual, mirrorLayout(usual, room, systems, tools)]) {
    const left = room.single ? (layout.fold < room.wide / 2 ? layout.fold : layout.fold - bedSize().half) : layout.fold - bedSize().half;
    const open = { x: left, y: layout.top - LOOK.square, wide: room.single ? bedSize().half : bedSize().wide, high: LOOK.page.high + LOOK.square };
    for (const [state, book] of Object.entries({ closed: { ...layout.closed, wide, high }, open })) {
      const plates = layout.plates[state];
      const boxes = [book, box(plates.systems, systems), box(plates.tools, tools)];
      for (const one of boxes) {
        const fits = one.x >= -0.5 && one.y >= 0 && one.x + one.wide <= room.wide + 0.5 && one.y + one.high <= room.high;
        holds(fits, `${state}: ${JSON.stringify(one)} in ${room.wide}x${room.high}`);
      }
      for (const [a, b] of [[0, 1], [0, 2], [1, 2]]) holds(apart(boxes[a], boxes[b]) >= 6, `${state}: ${JSON.stringify([boxes[a], boxes[b]])}`);
    }
  }
});

const box = ([x, y], { wide, high }) => ({ x, y, wide, high });
// How far two boxes are from each other, below 0 when they overlap.
const apart = (a, b) => Math.max(a.x - b.x - b.wide, b.x - a.x - a.wide, a.y - b.y - b.high, b.y - a.y - a.high);
