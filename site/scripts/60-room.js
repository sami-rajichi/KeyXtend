// How the window shows the book: which shape it takes, how large a unit is, and where everything lies on the desk.

// The shape for a window of `wide`×`high` pixels, with a unit's size.
function shapeFor(wide, high) {
  const { rooms, least } = LOOK;
  const unit = (name) => Math.min(wide / rooms[name].wide, high / rooms[name].high);
  if (unit("wide") >= least) return { shape: "wide", u: unit("wide") };
  const shape = unit("upright") >= unit("low") ? "upright" : "low";
  return { shape, u: unit(shape) };
}

// The room: the unit, the points a unit has in a picture, and the desk's size in units. The sizes of the shape's page and
// cover become the book's.
function roomFor(wide, high, sharp) {
  const { shape, u } = shapeFor(wide, high);
  Object.assign(LOOK, LOOK.shapes[shape]);
  const s = Math.min(u * sharp, Math.sqrt(LOOK.points / ((wide / u) * (high / u))));
  return { shape, u, s, sharp, single: shape !== "wide", wide: wide / u, high: high / u };
}

// Where the book and the two plates lie, all for a book that opens to the left: `systems` and `tools` are the plates'
// sizes. An Arabic one is the same in a mirror.
function layoutOf(room, systems, tools) {
  const need = LOOK.rooms[room.shape];
  const spare = { x: (room.wide - need.wide) / 2, y: (room.high - need.high) / 2 };
  const [wide, high] = closedSize();
  const { half } = bedSize();
  const top = spare.y + need.top;
  const lift = (LOOK.board + LOOK.block) * LOOK.lean;
  const fold = room.single ? spare.x + need.fold : room.wide / 2;
  const closed = { x: 0, y: top + lift - LOOK.square };
  const plates = { closed: {}, open: {} };
  if (room.shape === "wide") {
    closed.x = (room.wide - wide) / 2;
    const foot = closed.y + high - need.foot;
    const zone = (size) => (room.wide / 2 - half - size.wide) / 2;
    plates.closed = { systems: [closed.x + wide + need.beside, foot - systems.high], tools: [closed.x - need.beside - tools.wide, foot - tools.high] };
    plates.open = { systems: [room.wide - zone(systems) - systems.wide, foot - systems.high], tools: [zone(tools), foot - tools.high] };
  } else if (room.shape === "upright") {
    closed.x = (room.wide - wide) / 2;
    const y = closed.y + high + need.below;
    const middle = (size) => (room.wide - size.wide) / 2;
    plates.closed = { systems: [middle(systems), y], tools: [middle(tools), y + systems.high + need.apart] };
    plates.open = plates.closed;
  } else {
    closed.x = spare.x + need.fold - 1;
    const x = closed.x + wide + need.beside;
    const y = (room.high - systems.high - tools.high - need.apart) / 2;
    plates.closed = { systems: [x, y], tools: [x, y + systems.high + need.apart] };
    plates.open = plates.closed;
  }
  return { fold, top, closed, plates };
}

// The same layout for a book that opens to the right.
function mirrorLayout(layout, room, systems, tools) {
  const [wide] = closedSize();
  const turn = (spots) => ({
    systems: [room.wide - spots.systems[0] - systems.wide, spots.systems[1]],
    tools: [room.wide - spots.tools[0] - tools.wide, spots.tools[1]],
  });
  return {
    fold: room.wide - layout.fold,
    top: layout.top,
    closed: { x: room.wide - layout.closed.x - wide, y: layout.closed.y },
    plates: { closed: turn(layout.plates.closed), open: turn(layout.plates.open) },
  };
}
